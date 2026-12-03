//! `koharu-batch`: one chapter, end to end, from a terminal.

mod cli;
mod export;
mod machine;
mod prune;
mod report;
mod run;
mod source;

use anyhow::Result;
use clap::Parser;

use crate::cli::Command;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new("warn,koharu_batch=info,koharu_pipeline=info")
            }),
        )
        .with_writer(std::io::stderr)
        .init();
    let arguments = cli::Arguments::parse();
    match arguments.command {
        Command::Run(run) => run::run(&run).await,
        Command::Models(models) => {
            let budget = models.vram_budget.map(|mebibytes| mebibytes * 1024 * 1024);
            machine::report(&models.target, budget).await
        }
        Command::Report(report) => report::report(&report),
        Command::Prune(prune) => prune::prune(&prune).await,
    }
}
