use anyhow::Result;
use clap::Parser;
use {{crate_name}}::part_one::solution;

#[derive(Debug, Parser)]
struct Args {
    #[command(flatten)]
    common: utils::CommonArgs,
}

fn main() -> Result<()> {
    let args = Args::parse();
    args.common.setup_logger()?;

    let file = include_str!("../../part-one.txt");
    let result = solution(file)?;

    println!("{result}");

    Ok(())
}
