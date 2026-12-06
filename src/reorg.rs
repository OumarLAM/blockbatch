//! Chain reorganizations.
//!
//! Sometimes the node switches to a different chain: the last few blocks we
//! indexed are no longer part of the best chain. We must detect it, delete the
//! data of the abandoned blocks, and re-index from the fork point.

use anyhow::Result;
use postgres::Client;

use crate::db::Checkpoint;
use crate::node::Node;

/// Returns the height of the last block that is still on the node's best chain
/// (the fork point) if a reorganization happened, or `None` if our checkpoint
/// is still on the best chain.
///
/// TODO(week 2): implement it.
/// 1. Compare `checkpoint.hash` with `node.block_hash(checkpoint.height)`.
///    If they are equal (and the node's chain is not shorter than ours), return `None`.
/// 2. Otherwise walk down from `checkpoint.height`, comparing `db::stored_hash`
///    with `node.block_hash`, until both agree: that height is the fork point.
/// 3. Handle the case where the node's tip is now BELOW our checkpoint.
pub fn detect(_node: &Node, _db: &mut Client, _checkpoint: &Checkpoint) -> Result<Option<u64>> {
    Ok(None)
}

/// Deletes every block above `fork_height` (transactions and outputs follow via
/// ON DELETE CASCADE), un-spends the outputs those blocks had spent, and moves
/// the checkpoint back to `fork_height`. Everything in ONE transaction.
///
/// TODO(week 2): implement it.
pub fn rollback_to(_db: &mut Client, fork_height: u64) -> Result<()> {
    todo!("roll back the index to height {fork_height}")
}
