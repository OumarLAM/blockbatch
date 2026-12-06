//! The batch loop: read blocks from the node and commit them chunk by chunk.
//!
//! The rule that makes the indexer restartable: a batch's data AND the
//! checkpoint are written in ONE database transaction. If the process dies in
//! the middle of a batch, PostgreSQL rolls the whole batch back, and the next
//! run starts again from the last checkpoint. No duplicates, no gaps.

use std::ops::RangeInclusive;

use anyhow::Result;
use bitcoincore_rpc::bitcoin::Block;
use postgres::{Client, Transaction};
use tracing::info;

use crate::{batch, db, node::Node, reorg};

/// Indexes blocks until the database has caught up with the node's tip.
pub fn index_until_tip(node: &Node, db: &mut Client, batch_size: u64) -> Result<()> {
    loop {
        let tip = node.tip_height()?;
        let checkpoint = db::read_checkpoint(db)?;

        if let Some(cp) = &checkpoint {
            if let Some(fork_height) = reorg::detect(node, db, cp)? {
                reorg::rollback_to(db, fork_height)?;
                continue;
            }
        }

        match batch::next_batch(checkpoint.map(|c| c.height), tip, batch_size) {
            None => {
                info!(tip, "index is up to date");
                return Ok(());
            }
            Some(range) => process_batch(node, db, range)?,
        }
    }
}

fn process_batch(node: &Node, db: &mut Client, heights: RangeInclusive<u64>) -> Result<()> {
    let (first, last) = (*heights.start(), *heights.end());
    let mut tx = db.transaction()?;
    let mut last_hash = String::new();

    for height in heights {
        let block = node.block_at(height)?;
        last_hash = block.block_hash().to_string();
        insert_block(&mut tx, height, &block)?;
        store_transactions(&mut tx, height, &block)?;
    }

    tx.execute(
        "INSERT INTO checkpoint (id, height, hash) VALUES (1, $1, $2)
         ON CONFLICT (id) DO UPDATE SET height = EXCLUDED.height,
                                        hash = EXCLUDED.hash,
                                        updated_at = now()",
        &[&(last as i32), &last_hash],
    )?;
    tx.commit()?;

    info!(first, last, "batch committed");
    Ok(())
}

fn insert_block(tx: &mut Transaction<'_>, height: u64, block: &Block) -> Result<()> {
    tx.execute(
        "INSERT INTO blocks (height, hash, prev_hash, time, tx_count) VALUES ($1, $2, $3, $4, $5)",
        &[
            &(height as i32),
            &block.block_hash().to_string(),
            &block.header.prev_blockhash.to_string(),
            &(block.header.time as i64),
            &(block.txdata.len() as i32),
        ],
    )?;
    Ok(())
}

/// Stores the block's transactions and outputs, and marks spent outputs.
///
/// TODO(week 1): implement it. For each transaction, at index `position`:
/// 1. Insert a row in `transactions` (txid, block_height, position).
/// 2. Insert one row in `outputs` per output: value in satoshis, script_pubkey
///    as hex, and the address when the script has one
///    (`Address::from_script(&script, Network::Regtest)`).
/// 3. For each input that is not a coinbase input, set `spent_by_txid` on the
///    output it spends (previous_output.txid, previous_output.vout).
///
/// Watch out: an input can spend an output created earlier in the SAME block,
/// or in the same batch, so process transactions in order.
fn store_transactions(_tx: &mut Transaction<'_>, _height: u64, _block: &Block) -> Result<()> {
    Ok(())
}
