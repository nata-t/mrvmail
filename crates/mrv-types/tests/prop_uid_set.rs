//! Set laws for `UidSet`, checked against `BTreeSet<u32>` as the model, and
//! the `sequence-set` round trip (9.1.2).
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use mrv_types::UidSet;
use proptest::prelude::*;

fn uids() -> impl Strategy<Value = BTreeSet<u32>> {
    prop::collection::btree_set(1_u32..2_000, 0..150)
}

fn from_model(model: &BTreeSet<u32>) -> UidSet {
    model.iter().copied().collect()
}

fn to_model(set: &UidSet) -> BTreeSet<u32> {
    set.iter().collect()
}

fn ranges_are_normalized(set: &UidSet) -> bool {
    set.ranges()
        .windows(2)
        .all(|pair| u64::from(pair[0].1) + 1 < u64::from(pair[1].0))
        && set
            .ranges()
            .iter()
            .all(|&(low, high)| low >= 1 && low <= high)
}

proptest! {
    #[test]
    fn building_from_uids_loses_nothing(model in uids()) {
        let set = from_model(&model);
        prop_assert_eq!(to_model(&set), model.clone());
        prop_assert_eq!(set.len(), model.len() as u64);
        prop_assert_eq!(set.max(), model.iter().next_back().copied());
        prop_assert_eq!(set.min(), model.iter().next().copied());
        prop_assert!(ranges_are_normalized(&set));
        for uid in 0..2_010 {
            prop_assert_eq!(set.contains(uid), model.contains(&uid));
        }
    }

    #[test]
    fn sequence_set_round_trips(model in uids()) {
        let set = from_model(&model);
        let text = set.to_sequence_set();
        if model.is_empty() {
            prop_assert_eq!(text, "");
        } else {
            prop_assert_eq!(UidSet::parse_sequence_set(&text).unwrap(), set);
        }
    }

    #[test]
    fn union_and_difference_follow_the_model(a in uids(), b in uids()) {
        let (sa, sb) = (from_model(&a), from_model(&b));
        let union = sa.union(&sb);
        let difference = sa.difference(&sb);
        prop_assert_eq!(to_model(&union), a.union(&b).copied().collect::<BTreeSet<_>>());
        prop_assert_eq!(
            to_model(&difference),
            a.difference(&b).copied().collect::<BTreeSet<_>>()
        );
        prop_assert!(ranges_are_normalized(&union));
        prop_assert!(ranges_are_normalized(&difference));
        prop_assert_eq!(sa.union(&sb), sb.union(&sa));
        prop_assert_eq!(difference.union(&sb), union);
    }

    #[test]
    fn chunks_partition_the_set_in_order(model in uids(), size in 1_usize..64) {
        let set = from_model(&model);
        let chunks = set.chunks(size);
        let mut rebuilt = Vec::new();
        for chunk in &chunks {
            prop_assert!(!chunk.is_empty() && chunk.len() <= size as u64);
            prop_assert!(ranges_are_normalized(chunk));
            rebuilt.extend(chunk.iter());
        }
        prop_assert_eq!(rebuilt, model.iter().copied().collect::<Vec<_>>());
        let full = chunks.iter().filter(|c| c.len() == size as u64).count();
        prop_assert!(chunks.len() <= full + 1, "only the last chunk may be short");
    }

    #[test]
    fn descending_chunks_partition_the_set_newest_first(model in uids(), size in 1_usize..64) {
        let set = from_model(&model);
        let chunks = set.chunks_descending(size);
        let mut rebuilt = Vec::new();
        for chunk in &chunks {
            prop_assert!(!chunk.is_empty() && chunk.len() <= size as u64);
            prop_assert!(ranges_are_normalized(chunk));
            rebuilt.extend(chunk.iter().collect::<Vec<_>>().into_iter().rev());
        }
        prop_assert_eq!(rebuilt, model.iter().rev().copied().collect::<Vec<_>>());
        let short = chunks.iter().filter(|c| c.len() < size as u64).count();
        prop_assert!(short <= 1 && (short == 0 || chunks.last().unwrap().len() < size as u64));
    }
}
