mod cli;
mod commands;
mod git;
mod scan;
use std::println;

use cli::Args;
use cli::Op;
use tracing::{info, warn};

fn main() {
    let args = Args::from_cli();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    info!(user = "aris", "logged in");
    info!("logged in");
    warn!("warn");

    println!("Hello {:?}!", args.name);
    match args.op {
        Op::Fetch => commands::fetch::run(&args.name),
        Op::Update => commands::update::run(&args.name),
        Op::Log { count: _ } => commands::log::run(),
    }
}
