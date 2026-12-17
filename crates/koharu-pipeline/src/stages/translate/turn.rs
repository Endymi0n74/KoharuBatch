//! A page's turn of the conversation.

use std::future::IntoFuture;

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use koharu_llm::{
    KOHARU, PromptError, json_in_text,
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
use crate::stages::Failed;

/// The temperatures a local model is asked at again after its answer was cut
/// off or left a text blank, as one that kept repeating itself is: greedy, it
/// would answer the same way. OpenAI's Whisper falls back so
/// (`decode_with_fallback`, whisper/transcribe.py at 86098128).
const FALLBACK: [f64; 2] = [0.4, 0.8];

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
        let message = self.message(model)?;
        match Self::answer_tokens(model) {
            Some(answer) => {
                conversation
                    .context
                    .fit_request(
                        model,
                        &[Message::system(self.system.clone()), message.clone()],
                        answer,
                    )
                    .await?;
            }
            None => conversation.context.fit(model).await?,
        }
        let history: Vec<Message> = conversation
            .context
            .messages()
            .iter()
            .map(|message| Message::clone(message))
            .collect();
        let Some(mut asked) = self.ask(model, &message, history).await? else {
            return Ok(None);
        };
        // A small model can answer a page with its answer to the page
        // before, word for word, as Index-Translate 2B did on one of 16
        // Blue Archive pages; without that answer to copy, it reads the page.
        if self.echoes(&asked.0, conversation.last.as_ref()) {
            tracing::info!("the answer echoed the page before's; asking again without the history");
            let Some(again) = self.ask(model, &message, Vec::new()).await? else {
                return Ok(None);
            };
            asked = again;
        }
        let (translations, messages, usage) = asked;
        conversation.context.record([(remembered(messages), usage)]);
        conversation.last = Some((self.texts.to_vec(), translations.clone()));
        Ok(Some(translations))
    }

    /// The most tokens an answer may take of `model`'s window when the model
    /// runs here: a quarter, or half of a small window so a page's JSON still
    /// fits when memory is short and the load shrinks the context. A hosted
    /// provider keeps its own limit.
    fn answer_tokens(model: &DynModel<Completion>) -> Option<u64> {
        let spec = model.spec()?;
        if spec.provider.vendor() != KOHARU {
            return None;
        }
        let limit = u64::from(spec.input_limit()?);
        Some((limit / 4).max((limit / 2).min(2_048)))
    }

    /// The page asked after `history`, and again with each remedy for a
    /// refusal that's the page's own: its translations, the turn's messages,
    /// and their usage; `None` when the run stopped first.
    async fn ask(
        &self,
        model: &DynModel<Completion>,
        message: &Message,
        history: Vec<Message>,
    ) -> Result<Option<(Vec<String>, Vec<Message>, Usage)>> {
        let schema = schema(&self.keys)?;
        let local = model
            .spec()
            .is_some_and(|spec| spec.provider.vendor() == KOHARU);
        let max_tokens = Self::answer_tokens(model);
        let mut sent = history;
        let mut temperature = self.temperature;
        let mut fallback = 0usize;
        let mut reductions = 0usize;
        let mut blank_retried = false;
        loop {
            let Some(asked) = self
                .attempt(model, &schema, message, &sent, temperature, max_tokens)
                .await?
            else {
                return Ok(None);
            };
            match asked {
                Asked::Done(translations, messages, usage) => {
                    return Ok(Some((translations, messages, *usage)));
                }
                Asked::Refused(why, error) => {
                    let retry = match why {
                        Refusal::Blank if local => match FALLBACK.get(fallback) {
                            Some(&next) => {
                                fallback += 1;
                                temperature = Some(next);
                                tracing::info!(
                                    temperature = ?temperature,
                                    "the answer left a text blank; asking the page again"
                                );
                                true
                            }
                            None => false,
                        },
                        Refusal::Blank if !blank_retried => {
                            blank_retried = true;
                            tracing::info!("the answer left a text blank; asking the page again");
                            true
                        }
                        Refusal::CutOff if local => match FALLBACK.get(fallback) {
                            Some(&next) => {
                                fallback += 1;
                                temperature = Some(next);
                                if reductions == 0 {
                                    sent = halve(&sent);
                                    reductions = 1;
                                } else {
                                    sent.clear();
                                    reductions = 2;
                                }
                                tracing::info!(
                                    temperature = ?temperature,
                                    history = sent.len(),
                                    "the answer was cut off; asking the page again"
                                );
                                true
                            }
                            None => false,
                        },
                        Refusal::CutOff | Refusal::TooLong if !sent.is_empty() => {
                            let before = sent.len();
                            if reductions == 0 {
                                sent = halve(&sent);
                            } else {
                                sent.clear();
                            }
                            reductions = (reductions + 1).min(2);
                            if sent.len() == before {
                                sent.clear();
                            }
                            temperature = self.temperature;
                            tracing::info!(
                                history = sent.len(),
                                "the page didn't fit; asking it again with less history"
                            );
                            sent.len() < before
                        }
                        Refusal::Blocked if !sent.is_empty() => {
                            sent.clear();
                            reductions = 2;
                            temperature = self.temperature;
                            tracing::info!(
                                "the page was blocked; asking again without the history"
                            );
                            true
                        }
                        _ => false,
                    };
                    if !retry {
                        return Err(Failed(error).into());
                    }
                }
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
    /// stopped first. A request that failed for the page's own reason is
    /// refused, with what the model answered or why it stopped.
    async fn attempt(
        &self,
        model: &DynModel<Completion>,
        schema: &schemars::Schema,
        message: &Message,
        history: &[Message],
        temperature: Option<f64>,
        max_tokens: Option<u64>,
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
        if let Some(max_tokens) = max_tokens {
            request = request.max_tokens(max_tokens);
        }
        let request = request.history(history.to_vec());
        let response = tokio::select! {
            response = request.into_future() => match response {
                Ok(response) => response,
                Err(error) => {
                    let why = Refusal::of(&error);
                    let error = match error {
                        // The answer was cut off, which rig words as a cancelled run.
                        PromptError::Cancelled { reason, .. } => anyhow!(reason),
                        error => error.into(),
                    };
                    return match why {
                        Some(why) => Ok(Some(Asked::Refused(why, error))),
                        None => Err(error),
                    };
                }
            },
            () = self.cancel.cancelled() => return Ok(None),
        };
        let translations = match answers(&response.output(), &self.keys) {
            Ok(translations) => translations,
            Err(error) => {
                let why = if error.downcast_ref::<Blank>().is_some() {
                    Refusal::Blank
                } else {
                    Refusal::Misfit
                };
                return Ok(Some(Asked::Refused(why, error)));
            }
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

/// The newer half of `history`'s turns, each a page's texts and its answer;
/// none when one turn or fewer is left.
fn halve(history: &[Message]) -> Vec<Message> {
    let turns = history
        .iter()
        .filter(|message| matches!(message, Message::User { .. }))
        .count();
    if turns <= 1 {
        return Vec::new();
    }
    let keep = turns.div_ceil(2);
    let skip = turns - keep;
    let mut seen = 0;
    let mut start = 0;
    for (index, message) in history.iter().enumerate() {
        if matches!(message, Message::User { .. }) {
            if seen == skip {
                start = index;
                break;
            }
            seen += 1;
        }
    }
    history[start..].to_vec()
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

/// Why a page got no answer it can take; a refusal is the page's alone.
#[derive(Clone, Copy, Debug)]
enum Refusal {
    /// The provider blocked the page, or its answer, for its content.
    Blocked,
    /// The page doesn't fit the model's window.
    TooLong,
    /// The answer was cut off.
    CutOff,
    /// The answer doesn't fit its schema.
    Misfit,
    /// The answer leaves a text blank, which the schema allows.
    Blank,
}

impl Refusal {
    fn of(error: &PromptError) -> Option<Self> {
        match error {
            PromptError::Report(report) if report.refusal => Some(Self::Blocked),
            PromptError::Report(report) if report.is_context_overflow() => Some(Self::TooLong),
            // rig words an answer that was cut off as a cancelled run.
            PromptError::Cancelled { .. } => Some(Self::CutOff),
            _ => None,
        }
    }
}

/// A page's answer, or why the page was refused.
enum Asked {
    Done(Vec<String>, Vec<Message>, Box<Usage>),
    Refused(Refusal, anyhow::Error),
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
    use koharu_llm::rig::completion::{AssistantMessage, FinishReason};
    use rig_core::{
        catalog::ModelSpec,
        providers::registry::ProviderId,
        test_utils::{MockCompletionModel, MockTurn},
    };

    use super::*;

    fn local(window: u32) -> ModelSpec {
        ModelSpec::new(ProviderId::declare(KOHARU).expect("a vendor"), "mock")
            .with_context_window(window)
    }

    async fn answer(mock: &MockCompletionModel) -> Result<Option<Vec<String>>> {
        let cancel = CancellationToken::new();
        let texts = ["ぎゃああ".to_owned()];
        let turn = Turn::new("Translate.".to_owned(), &texts, None, None, None, &cancel);
        turn.take(&mut Conversation::new(), &mock.clone().erase())
            .await
    }

    #[tokio::test]
    async fn a_local_answer_cut_off_is_asked_for_again_sampled() -> Result<()> {
        let mock = MockCompletionModel::from_turns([
            MockTurn::text(r#"{"01": "Aaaaaa"#).with_finish_reason(FinishReason::Length),
            MockTurn::text(r#"{"01": "Argh!"}"#),
        ])
        .priced_as(local(4096));
        assert_eq!(answer(&mock).await?.expect("an answer"), ["Argh!"]);
        let requests = mock.requests();
        let temperatures: Vec<_> = requests.iter().map(|asked| asked.temperature).collect();
        assert_eq!(temperatures, [None, Some(FALLBACK[0])]);
        assert!(requests.iter().all(|asked| asked.max_tokens == Some(2_048)));
        Ok(())
    }

    #[tokio::test]
    async fn a_local_answer_cut_off_twice_fails_its_page_alone() -> Result<()> {
        let cut = || MockTurn::text(r#"{"01": "Aaaaaa"#).with_finish_reason(FinishReason::Length);
        let mock = MockCompletionModel::from_turns([cut(), cut(), cut()]).priced_as(local(4096));
        let error = answer(&mock).await.expect_err("a refused page");
        assert!(error.is::<Failed>(), "{error:#}");
        let temperatures: Vec<_> = mock
            .requests()
            .iter()
            .map(|asked| asked.temperature)
            .collect();
        assert_eq!(temperatures, [None, Some(FALLBACK[0]), Some(FALLBACK[1])]);
        Ok(())
    }

    #[tokio::test]
    async fn a_failed_hosted_page_leaves_the_next_page_to_be_translated() -> Result<()> {
        let mock = MockCompletionModel::from_turns([
            MockTurn::text(r#"{"01": " "}"#),
            MockTurn::text(r#"{"01": " "}"#),
            MockTurn::text(r#"{"01": "Hello"}"#),
        ])
        .priced_as(ModelSpec::new(
            ProviderId::declare("lmstudio").expect("a vendor"),
            "mock",
        ));
        let model = mock.clone().erase();
        let cancel = CancellationToken::new();
        let mut conversation = Conversation::new();
        let first = ["ぎゃああ".to_owned()];
        let first = Turn::new("Translate.".to_owned(), &first, None, None, None, &cancel);
        let error = first
            .take(&mut conversation, &model)
            .await
            .expect_err("a blank page fails alone");
        assert!(error.is::<Failed>(), "{error:#}");
        let next_texts = ["やあ".to_owned()];
        let next = Turn::new(
            "Translate.".to_owned(),
            &next_texts,
            None,
            None,
            None,
            &cancel,
        );
        assert_eq!(
            next.take(&mut conversation, &model)
                .await?
                .expect("the next page's answer"),
            ["Hello"]
        );
        assert_eq!(mock.requests().len(), 3, "one retry, then the next page");
        assert_eq!(
            conversation.last,
            Some((next_texts.to_vec(), vec!["Hello".to_owned()]))
        );
        Ok(())
    }

    #[tokio::test]
    async fn a_full_window_keeps_a_quarter_for_the_answer() -> Result<()> {
        let mock = MockCompletionModel::from_turns([MockTurn::text(r#"{"01": "Argh!"}"#)])
            .priced_as(local(32_768));
        assert_eq!(answer(&mock).await?.expect("an answer"), ["Argh!"]);
        assert_eq!(mock.requests()[0].max_tokens, Some(8_192));
        Ok(())
    }

    #[test]
    fn a_halved_history_keeps_the_newer_turns_whole() {
        let turn = |n: usize| {
            vec![
                Message::user(format!("page {n}")),
                Message::assistant(format!("answer {n}")),
            ]
        };
        let history: Vec<Message> = (1..=4).flat_map(turn).collect();
        assert_eq!(halve(&history), [turn(3), turn(4)].concat());
        assert!(halve(&history[..2]).is_empty());
        assert!(halve(&[]).is_empty());
    }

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
