//! PostgreSQL access: schema migration and checkpoint reads.

use anyhow::{Context, Result};
use postgres::{Client, NoTls};

const SCHEMA: &str = include_str!("../migrations/001_schema.sql");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub height: u64,
    pub hash: String,
}

pub fn connect(database_url: &str) -> Result<Client> {
    let mut client = Client::connect(database_url, NoTls)
        .context("cannot connect to PostgreSQL: is the database running?")?;
    client
        .batch_execute("SET client_min_messages TO warning")
        .context("cannot configure the database session")?;
    client
        .batch_execute(SCHEMA)
        .context("cannot apply the database schema")?;
    Ok(client)
}

/// Last fully committed block, or `None` on a fresh database.
pub fn read_checkpoint(db: &mut Client) -> Result<Option<Checkpoint>> {
    let row = db.query_opt("SELECT height, hash FROM checkpoint WHERE id = 1", &[])?;
    Ok(row.map(|r| Checkpoint {
        height: r.get::<_, i32>(0) as u64,
        hash: r.get(1),
    }))
}

/// Hash we stored for the block at `height`, if any.
#[allow(dead_code)] // used by reorg::detect (week 2)
pub fn stored_hash(db: &mut Client, height: u64) -> Result<Option<String>> {
    let row = db.query_opt(
        "SELECT hash FROM blocks WHERE height = $1",
        &[&(height as i32)],
    )?;
    Ok(row.map(|r| r.get(0)))
}
