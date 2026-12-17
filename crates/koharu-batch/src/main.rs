//! `koharu-batch`: one chapter, end to end, from a terminal.

mod cli;
mod export;
mod machine;
mod prune;
mod report;
mod run;
mod source;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use crate::cli::Command;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new("warn,koharu_batch=info,koharu_pipeline=info")
            }),
        )
        .with_writer(std::io::stderr)
        .init();
    let arguments = cli::Arguments::parse();
    let result = match arguments.command {
        Command::Run(run) => run::run(&run).await,
        Command::Models(models) => {
            let budget = models.vram_budget.map(|mebibytes| mebibytes * 1024 * 1024);
            machine::report(&models.target, budget).await
        }
        Command::Report(report) => report::report(&report),
        Command::Prune(prune) => prune::prune(&prune).await,
    };
    ExitCode::from(finish(result))
}

/// Prints the error's message, the last line of stderr the app reports a failed
/// exit with, and gives the process exit code: 0 on success, 1 on failure.
fn finish(result: Result<()>) -> u8 {
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error:#}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use koharu_pipeline::Stage;

    use super::*;
    use crate::run::{PageFailure, PageFailures};

    #[test]
    fn failed_pages_exit_with_a_nonzero_code() {
        let error: anyhow::Error = PageFailures(vec![PageFailure {
            page: 2,
            stage: Stage::Translate,
            reason: "the answer left text 01 blank".to_owned(),
        }])
        .into();
        assert_eq!(finish(Err(error)), 1);
    }

    #[test]
    fn a_clean_run_exits_with_code_zero() {
        assert_eq!(finish(Ok(())), 0);
    }
}
