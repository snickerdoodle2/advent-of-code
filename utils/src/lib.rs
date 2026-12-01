use anyhow::{Context, Result};
use clap::Args;
use log::LevelFilter;

#[derive(Args, Debug)]
pub struct CommonArgs {
    #[arg(short, action = clap::ArgAction::Count)]
    verbosity: u8,
}

impl CommonArgs {
    pub fn setup_logger(&self) -> Result<()> {
        env_logger::builder()
            .filter_level(log_level(self.verbosity))
            .parse_default_env()
            .try_init()
            .context("error setting up logger")
    }
}

fn log_level(verbosity: u8) -> LevelFilter {
    match verbosity {
        0 => LevelFilter::Error,
        1 => LevelFilter::Warn,
        2 => LevelFilter::Info,
        3 => LevelFilter::Debug,
        _ => LevelFilter::Trace,
    }
}
