use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "gitop", version, about, long_about)]
pub struct Args {
    /// directory of the operation
    #[arg(short = 'd', long = "dir", default_value = ".")]
    pub name: PathBuf,

    #[command(subcommand)]
    pub op: Op,
}

#[derive(Subcommand)]
pub enum Op {
    Fetch,
    /// fetch, then fast-forward all local branches
    Update,
    Log {
        #[arg(short, long, default_value_t = 10)]
        count: usize,
    },
}
impl Args {
    pub fn from_cli() -> Self {
        Self::parse()
    }
}
