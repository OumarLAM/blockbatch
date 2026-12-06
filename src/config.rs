use clap::{Parser, Subcommand};

/// A restartable Bitcoin block indexer, built like a banking batch job.
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Cli {
    #[command(flatten)]
    pub config: Config,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Index blocks from the last checkpoint up to the node's tip.
    Index {
        /// Keep running and poll the node for new blocks every N seconds.
        #[arg(long, value_name = "SECONDS")]
        follow: Option<u64>,
    },
    /// Show the checkpoint and how far it is behind the node's tip.
    Status,
}

#[derive(clap::Args, Debug, Clone)]
pub struct Config {
    #[arg(
        long,
        env = "BITCOIN_RPC_URL",
        default_value = "http://127.0.0.1:18443"
    )]
    pub rpc_url: String,

    #[arg(long, env = "BITCOIN_RPC_USER", default_value = "blockbatch")]
    pub rpc_user: String,

    #[arg(long, env = "BITCOIN_RPC_PASSWORD", default_value = "blockbatch")]
    pub rpc_password: String,

    #[arg(
        long,
        env = "DATABASE_URL",
        default_value = "postgres://blockbatch:blockbatch@127.0.0.1:5432/blockbatch"
    )]
    pub database_url: String,

    /// Number of blocks committed together in one database transaction.
    #[arg(long, env = "BATCH_SIZE", default_value_t = 50)]
    pub batch_size: u64,
}
