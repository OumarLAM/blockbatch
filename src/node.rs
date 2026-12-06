//! Thin wrapper around Bitcoin Core's JSON-RPC interface.

use anyhow::{Context, Result};
use bitcoincore_rpc::bitcoin::Block;
use bitcoincore_rpc::{Auth, Client, RpcApi};

use crate::config::Config;

pub struct Node {
    client: Client,
}

impl Node {
    pub fn connect(config: &Config) -> Result<Self> {
        let auth = Auth::UserPass(config.rpc_user.clone(), config.rpc_password.clone());
        let client = Client::new(&config.rpc_url, auth)
            .with_context(|| format!("cannot create RPC client for {}", config.rpc_url))?;
        Ok(Self { client })
    }

    /// Height of the node's best chain.
    pub fn tip_height(&self) -> Result<u64> {
        self.client
            .get_block_count()
            .context("getblockcount failed: is bitcoind running?")
    }

    /// Hash of the block at `height` in the node's best chain, as a hex string.
    #[allow(dead_code)] // used by reorg::detect (week 2)
    pub fn block_hash(&self, height: u64) -> Result<String> {
        let hash = self
            .client
            .get_block_hash(height)
            .with_context(|| format!("getblockhash {height} failed"))?;
        Ok(hash.to_string())
    }

    /// Full block (header + transactions) at `height` in the node's best chain.
    pub fn block_at(&self, height: u64) -> Result<Block> {
        let hash = self
            .client
            .get_block_hash(height)
            .with_context(|| format!("getblockhash {height} failed"))?;
        self.client
            .get_block(&hash)
            .with_context(|| format!("getblock {hash} failed"))
    }
}
