//! Derivation: sparse proto field numbers onto dense 0-based ordinals.
//!
//! Port of `deriveOrdinals` in `ordinal.go`. The space is every live field
//! number plus every reserved number below the highest live one; the ordinal is
//! the position in that sorted space.

use super::gosort::sort_slice;
use super::types::ReservedRange;
use std::collections::{BTreeMap, BTreeSet};

/// How many slots one message may occupy.
pub const MAX_ORDINAL_SPACE: usize = 8192;

/// What `derive_ordinals` found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Derived {
    /// Field number to ordinal.
    pub ordinals: BTreeMap<i32, i32>,
    /// The reserved numbers that took a slot, sorted.
    pub held: Vec<i32>,
    /// Whether the space had to be truncated at `MAX_ORDINAL_SPACE`.
    pub truncated: bool,
}

/// Maps proto field numbers onto dense 0-based ordinals.
pub fn derive_ordinals(numbers: &[i32], reserved: &[ReservedRange]) -> Derived {
    let mut out = Derived::default();
    if numbers.is_empty() {
        return out;
    }
    let mut space: BTreeSet<i32> = numbers.iter().copied().collect();
    let max_live = numbers.iter().copied().max().unwrap_or(0).max(0);
    let mut held: Vec<i32> = Vec::new();

    'ranges: for r in reserved {
        if r.start > max_live {
            continue;
        }
        let end = r.end.min(max_live);
        let mut n = r.start;
        while n <= end {
            if !space.contains(&n) {
                if space.len() >= MAX_ORDINAL_SPACE {
                    out.truncated = true;
                    break 'ranges;
                }
                space.insert(n);
                held.push(n);
            }
            n = n.wrapping_add(1);
        }
    }
    if out.truncated {
        space = numbers.iter().copied().collect();
        held = Vec::new();
    }
    let mut all: Vec<i32> = space.into_iter().collect();
    sort_slice(&mut all, |a, b| a < b);
    for (i, n) in all.into_iter().enumerate() {
        out.ordinals.insert(n, i as i32);
    }
    sort_slice(&mut held, |a, b| a < b);
    out.held = held;
    out
}
