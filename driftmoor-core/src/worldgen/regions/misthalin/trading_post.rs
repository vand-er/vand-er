//! The Trading Post, the town whose counterpart is the Grand Exchange.
//! Its whole build is in this file, so one agent can own the town; helpers it shares
//! with other towns stay in the kingdom module (`super`).

use super::*;

/// The Trading Post's plaza and booths are still the old map's (`legacy_stamp`); only its
/// map label is laid here.
pub(super) fn build(b: &mut Builder) {
    b.label("Trading Post", t(796, 400), L::Area);
}
