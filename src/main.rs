mod batch;
mod config;
mod db;
mod indexer;
mod node;
mod reorg;

use std::{thread, time::Duration};

use anyhow::Result;
use clap::Parser;
use tracing::info;
use tracing_subscriber::EnvFilter;

use config::{Cli, Command};

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    let node = node::Node::connect(&cli.config)?;
    let mut db = db::connect(&cli.config.database_url)?;

    match cli.command {
        Command::Index { follow: None } => {
            indexer::index_until_tip(&node, &mut db, cli.config.batch_size)?;
        }
        Command::Index {
            follow: Some(seconds),
        } => loop {
            indexer::index_until_tip(&node, &mut db, cli.config.batch_size)?;
            thread::sleep(Duration::from_secs(seconds));
        },
        Command::Status => {
            let tip = node.tip_height()?;
            match db::read_checkpoint(&mut db)? {
                None => info!(tip, "nothing indexed yet"),
                Some(cp) => info!(
                    checkpoint = cp.height,
                    hash = %cp.hash,
                    tip,
                    behind = tip.saturating_sub(cp.height),
                    "status"
                ),
            }
        }
    }
    Ok(())
}
