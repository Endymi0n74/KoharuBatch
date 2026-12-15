//! A page's turn of the conversation.

use std::future::IntoFuture;

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use koharu_llm::{
    PromptError, json_in_text,
    rig::{
        completion::{
            AssistantContent, GenerationOptions, Message, Reasoning, Usage,
            message::{DocumentSourceKind, Image, ImageMediaType, UserContent},
        },
        driver::DynModel,
        operation::Completion,
    },
};
use serde_json::{Map, Value, json};
use tokio_util::sync::CancellationToken;

use super::Conversation;

pub(super) struct Turn<'a> {
    system: String,
    page: String,
    keys: Vec<String>,
    texts: &'a [String],
    /// The page, which the model sees with its texts.
    image: Option<&'a str>,
    reasoning: Option<Reasoning>,
    temperature: Option<f64>,
    cancel: &'a CancellationToken,
}

impl<'a> Turn<'a> {
    pub(super) fn new(
        system: String,
        texts: &'a [String],
        image: Option<&'a str>,
        reasoning: Option<Reasoning>,
        temperature: Option<f64>,
        cancel: &'a CancellationToken,
    ) -> Self {
        let keys = keys(texts.len());
        Self {
            system,
            page: numbered(&keys, texts.iter().map(String::as_str)),
            keys,
            texts,
            image,
            reasoning,
            temperature,
            cancel,
        }
    }

    /// The page's translations, recorded in `conversation` once they pass;
    /// `None` when the run stopped first.
    pub(super) async fn take(
        self,
        conversation: &mut Conversation,
        model: &DynModel<Completion>,
    ) -> Result<Option<Vec<String>>> {
        conversation.context.fit(model).await?;
        let history: Vec<Message> = conversation
            .context
            .messages()
            .iter()
            .map(|message| Message::clone(message))
            .collect();
        let Some(mut asked) = self.ask(model, history).await? else {
            return Ok(None);
        };
        // A small model can answer a page with its answer to the page
        // before, word for word, as Index-Translate 2B did on one of 16
        // Blue Archive pages; without that answer to copy, it reads the page.
        if self.echoes(&asked.0, conversation.last.as_ref()) {
            tracing::info!("the answer echoed the page before's; asking again without the history");
            let Some(again) = self.ask(model, Vec::new()).await? else {
                return Ok(None);
            };
            asked = again;
        }
        let (translations, messages, usage) = asked;
        conversation.context.record([(remembered(messages), usage)]);
        conversation.last = Some((self.texts.to_vec(), translations.clone()));
        Ok(Some(translations))
    }

    /// The page asked after `history`: its translations, the turn's
    /// messages, and their usage; `None` when the run stopped first. An answer
    /// that leaves a text blank is asked again once, as a sentence split over
    /// balloons ends sooner in the target; a local model, which decodes
    /// greedily, is asked twice at 0.4 and 0.8, as Whisper falls back.
    async fn ask(
        &self,
        model: &DynModel<Completion>,
        history: Vec<Message>,
    ) -> Result<Option<(Vec<String>, Vec<Message>, Usage)>> {
        let message = self.message(model)?;
        let schema = schema(&self.keys)?;
        let local = model
            .spec()
            .is_some_and(|spec| spec.provider.vendor() == koharu_llm::KOHARU);
        let retries: Vec<Option<f64>> = if local {
            vec![Some(0.4), Some(0.8)]
        } else {
            vec![self.temperature]
        };
        let mut retries = retries.into_iter();
        let mut temperature = self.temperature;
        loop {
            let Some(asked) = self
                .attempt(model, &schema, &message, &history, temperature)
                .await?
            else {
                return Ok(None);
            };
            match asked {
                Asked::Done(translations, messages, usage) => {
                    return Ok(Some((translations, messages, *usage)));
                }
                Asked::Blank(error) => match retries.next() {
                    Some(next) => {
                        tracing::info!(
                            temperature = ?next,
                            "the answer left a text blank; asking the page again"
                        );
                        temperature = next;
                    }
                    None => return Err(error),
                },
            }
        }
    }

    /// The page as the model reads it: the image, when it sees pages, and its
    /// numbered texts.
    fn message(&self, model: &DynModel<Completion>) -> Result<Message> {
        let mut content = Vec::new();
        if let Some(image) = self.image {
            ensure!(
                model.spec().is_some_and(|spec| spec.input.image),
                "the translation model reads no images; turn vision off"
            );
            content.push(UserContent::Image(Image {
                data: DocumentSourceKind::Base64(image.to_owned()),
                media_type: Some(ImageMediaType::JPEG),
                detail: None,
                native: None,
            }));
        }
        content.push(UserContent::text(self.page.clone()));
        Ok(Message::from(content))
    }

    /// `message` asked after `history` at `temperature`; `None` when the run
    /// stopped first. What's left to refuse once rig holds the answer to the
    /// schema is a blank text.
    async fn attempt(
        &self,
        model: &DynModel<Completion>,
        schema: &schemars::Schema,
        message: &Message,
        history: &[Message],
        temperature: Option<f64>,
    ) -> Result<Option<Asked>> {
        let mut options = GenerationOptions::default();
        if let Some(reasoning) = self.reasoning {
            options = options.reasoning(reasoning);
        }
        let mut request = koharu_llm::answers(model, schema.clone())
            .preamble(&self.system)
            .options(options)
            .build()
            .prompt(message.clone());
        if let Some(temperature) = temperature {
            request = request.temperature(temperature);
        }
        let request = request.history(history.to_vec());
        let response = tokio::select! {
            response = request.into_future() => response.map_err(|error| match error {
                // The answer was cut off, which rig words as a cancelled run.
                PromptError::Cancelled { reason, .. } => anyhow!(reason),
                error => error.into(),
            })?,
            () = self.cancel.cancelled() => return Ok(None),
        };
        let translations = match answers(&response.output(), &self.keys) {
            Ok(translations) => translations,
            Err(error) if error.downcast_ref::<Blank>().is_some() => {
                return Ok(Some(Asked::Blank(error)));
            }
            Err(error) => return Err(error),
        };
        // The first call's covers the history, the page, and an answer, as the
        // conversation keeps them; one asked again also read the first answer.
        let usage = response
            .completion_calls
            .first()
            .map_or_else(Usage::default, |call| call.usage);
        Ok(Some(Asked::Done(
            translations,
            response.messages,
            Box::new(usage),
        )))
    }

    /// Whether `translations` repeat the `last` page's, in order, for at least
    /// two texts and half of them, though the texts differ.
    fn echoes(&self, translations: &[String], last: Option<&(Vec<String>, Vec<String>)>) -> bool {
        let Some((texts, answers)) = last else {
            return false;
        };
        let same = translations
            .iter()
            .zip(answers)
            .filter(|(new, old)| new == old)
            .count();
        texts.as_slice() != self.texts && same >= 2 && 2 * same >= translations.len()
    }
}

/// A turn's messages as the conversation keeps them: the page's texts and
/// the answer. The image, the reasoning, and an answer that had to be asked for
/// again served this turn alone; kept, every later turn would send them again,
/// and they'd fill the context.
fn remembered(mut messages: Vec<Message>) -> Vec<Message> {
    let answer = messages.pop();
    messages.truncate(1);
    messages
        .into_iter()
        .chain(answer)
        .map(|message| match message {
            Message::User { mut content } => {
                content.retain(|part| !matches!(part, UserContent::Image(_)));
                Message::User { content }
            }
            Message::Assistant(mut turn) => {
                turn.content
                    .retain(|part| !matches!(part, AssistantContent::Reasoning(_)));
                Message::Assistant(turn)
            }
            message => message,
        })
        .collect()
}

/// A page's answer, or the one thing left to refuse once rig held it to the
/// schema: a text left blank.
enum Asked {
    Done(Vec<String>, Vec<Message>, Box<Usage>),
    Blank(anyhow::Error),
}

/// An answer that leaves a text blank, which may fill on the next ask.
#[derive(Debug)]
struct Blank(String);

impl std::fmt::Display for Blank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Blank {}

/// A key for each of `count` texts, numbered from 1 and padded to one width,
/// so they sort in reading order wherever an object's keys are sorted. The
/// width has a digit to spare, so every key opens with a 0: JavaScript puts
/// a key that reads as a whole number, such as `10`, at the front of an
/// object, and LM Studio, which parses the schema so, would ask for the
/// answer's texts in that order.
fn keys(count: usize) -> Vec<String> {
    let width = count.to_string().len() + 1;
    (1..=count)
        .map(|number| format!("{number:0width$}"))
        .collect()
}

/// The page as a JSON object of `keys` to `texts`, a text a line, in order.
fn numbered<'t>(keys: &[String], texts: impl Iterator<Item = &'t str>) -> String {
    let lines = keys
        .iter()
        .zip(texts)
        .map(|(key, text)| format!("  {}: {}", json!(key), json!(text)))
        .collect::<Vec<_>>();
    format!("{{\n{}\n}}", lines.join(",\n"))
}

/// An object with a string for each of `keys`. Every property is required,
/// so rig's rewrite toward strict mode leaves it as it is.
fn schema(keys: &[String]) -> Result<schemars::Schema> {
    let properties: Map<String, Value> = keys
        .iter()
        .map(|key| (key.clone(), json!({"type": "string"})))
        .collect();
    schemars::Schema::try_from(json!({
        "type": "object",
        "properties": properties,
        "required": keys,
        "additionalProperties": false,
    }))
    .context("the answer's schema isn't valid")
}

/// The translation for each of `keys` in `answer`, which must hold exactly
/// those keys, each a text that isn't blank. A model asked in its prompt can
/// write prose or a code fence around it.
fn answers(answer: &str, keys: &[String]) -> Result<Vec<String>> {
    let mut answer: Map<String, Value> =
        json_in_text(answer).context("the answer isn't a JSON object")?;
    let translations = keys
        .iter()
        .map(|key| match answer.remove(key) {
            Some(Value::String(text)) if !text.trim().is_empty() => Ok(text.trim().to_owned()),
            Some(Value::String(_)) => {
                Err(Blank(format!("the answer leaves text {key} blank")).into())
            }
            Some(_) => bail!("the answer for text {key} isn't text"),
            None => bail!("the answer leaves text {key} out"),
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(answer.is_empty(), "the answer has texts the page doesn't");
    Ok(translations)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use koharu_llm::rig::completion::AssistantMessage;

    use super::*;

    #[test]
    fn the_conversation_keeps_no_image_reasoning_or_refused_answer() {
        let image = UserContent::Image(Image {
            data: DocumentSourceKind::Base64("AAAA".to_owned()),
            media_type: Some(ImageMediaType::JPEG),
            detail: None,
            native: None,
        });
        let answer = AssistantMessage::new(vec![
            AssistantContent::reasoning("Sensei is the reader."),
            AssistantContent::text("{\"01\": \"Hi\"}"),
        ]);
        let kept = remembered(vec![
            Message::from(vec![image, UserContent::text("{\"01\": \"やあ\"}")]),
            Message::assistant("{}"),
            Message::user("Answer again."),
            Message::Assistant(answer),
        ]);
        assert_eq!(
            kept,
            [
                Message::user("{\"01\": \"やあ\"}"),
                Message::assistant("{\"01\": \"Hi\"}"),
            ]
        );
    }

    #[test]
    fn keys_sort_in_reading_order_and_none_is_a_whole_number() {
        let mut sorted = keys(12);
        sorted.sort();
        assert_eq!(sorted, keys(12));
        assert_eq!(keys(12)[0], "001");
        assert!(keys(12).iter().all(|key| key.starts_with('0')));
    }

    #[test]
    fn an_answer_must_hold_every_text_and_no_other() {
        let keys = keys(2);
        assert_eq!(
            answers(r#"{"01": " One ", "02": "Two"}"#, &keys).expect("an answer"),
            ["One", "Two"]
        );
        assert!(answers(r#"{"01": "One"}"#, &keys).is_err());
        let blank = answers(r#"{"01": "One", "02": " "}"#, &keys).unwrap_err();
        assert!(blank.downcast_ref::<Blank>().is_some());
        assert!(answers(r#"{"01": "One", "02": "Two", "03": "Three"}"#, &keys).is_err());
        assert!(answers("One, Two", &keys).is_err());
        let fenced = indoc! {r#"
            ```json
            {"01": "One", "02": "Two"}
            ```"#
        };
        assert_eq!(answers(fenced, &keys).expect("an answer"), ["One", "Two"]);
    }
}
