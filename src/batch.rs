//! Batch planning: which block heights should the next batch process?
//!
//! This module is pure (no I/O), so it is fully unit-tested.

use std::ops::RangeInclusive;

/// Returns the range of heights to index next, or `None` if the index is up to date.
///
/// - `checkpoint`: height of the last fully committed block, `None` on a fresh database.
/// - `tip`: current height of the node's best chain.
/// - `batch_size`: maximum number of blocks per batch (must be > 0).
pub fn next_batch(
    checkpoint: Option<u64>,
    tip: u64,
    batch_size: u64,
) -> Option<RangeInclusive<u64>> {
    assert!(batch_size > 0, "batch_size must be greater than 0");
    let start = match checkpoint {
        None => 0,
        Some(h) => h + 1,
    };
    if start > tip {
        return None;
    }
    let end = (start + batch_size - 1).min(tip);
    Some(start..=end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_database_starts_at_genesis() {
        assert_eq!(next_batch(None, 500, 50), Some(0..=49));
    }

    #[test]
    fn resumes_right_after_the_checkpoint() {
        assert_eq!(next_batch(Some(49), 500, 50), Some(50..=99));
    }

    #[test]
    fn last_batch_is_capped_at_the_tip() {
        assert_eq!(next_batch(Some(480), 500, 50), Some(481..=500));
    }

    #[test]
    fn nothing_to_do_when_up_to_date() {
        assert_eq!(next_batch(Some(500), 500, 50), None);
    }

    #[test]
    fn genesis_only_chain() {
        assert_eq!(next_batch(None, 0, 50), Some(0..=0));
        assert_eq!(next_batch(Some(0), 0, 50), None);
    }

    #[test]
    #[should_panic]
    fn zero_batch_size_is_rejected() {
        next_batch(None, 10, 0);
    }
}
