//! A set of IMAP UIDs kept as sorted, disjoint, inclusive ranges
//! (RFC 9051 §2.3.1.1). Sync remembers a folder's known UIDs this way, so a
//! `UID FETCH` for 50,000 messages is `1:50000`, not a 300 KB list.
mod sequence_set;

#[cfg(test)]
#[path = "uid_set/uid_set_tests.rs"]
mod tests;

pub use sequence_set::UidSetParseError;

// ANCHOR: uid_set
/// UIDs as ascending `(low, high)` ranges that never overlap or touch, so
/// every set has exactly one representation and `==` compares contents.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct UidSet {
    ranges: Vec<(u32, u32)>,
}
// ANCHOR_END: uid_set

impl UidSet {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn single(uid: u32) -> Self {
        Self::range(uid, uid)
    }

    /// Every UID from `low` to `high` inclusive, in either order.
    #[must_use]
    pub fn range(low: u32, high: u32) -> Self {
        let mut set = Self::new();
        set.insert_range(low, high);
        set
    }

    pub fn insert(&mut self, uid: u32) {
        self.insert_range(uid, uid);
    }

    // ANCHOR: insert_range
    /// Adds `low..=high` (either order), merging with the ranges it overlaps
    /// or touches. UID 0 doesn't exist (`nz-number`), so it is skipped.
    pub fn insert_range(&mut self, low: u32, high: u32) {
        let (mut low, mut high) = if low <= high {
            (low, high)
        } else {
            (high, low)
        };
        if high == 0 {
            return;
        }
        low = low.max(1);
        // Ranges ending before `low - 1` stay in front; ranges starting after
        // `high + 1` stay behind; everything between merges into one.
        let first = self
            .ranges
            .partition_point(|&(_, end)| u64::from(end) + 1 < u64::from(low));
        let last = self
            .ranges
            .partition_point(|&(start, _)| u64::from(start) <= u64::from(high) + 1);
        if first < last {
            low = low.min(self.ranges[first].0);
            high = high.max(self.ranges[last - 1].1);
        }
        self.ranges.splice(first..last, [(low, high)]);
    }
    // ANCHOR_END: insert_range

    #[must_use]
    pub fn contains(&self, uid: u32) -> bool {
        let index = self.ranges.partition_point(|&(_, end)| end < uid);
        self.ranges
            .get(index)
            .is_some_and(|&(start, _)| start <= uid)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// How many UIDs the set holds.
    #[must_use]
    pub fn len(&self) -> u64 {
        self.ranges
            .iter()
            .map(|&(low, high)| u64::from(high - low) + 1)
            .sum()
    }

    #[must_use]
    pub fn min(&self) -> Option<u32> {
        self.ranges.first().map(|&(low, _)| low)
    }

    #[must_use]
    pub fn max(&self) -> Option<u32> {
        self.ranges.last().map(|&(_, high)| high)
    }

    /// The ranges as stored: ascending, disjoint, inclusive.
    #[must_use]
    pub fn ranges(&self) -> &[(u32, u32)] {
        &self.ranges
    }

    /// Every UID, ascending.
    pub fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        self.ranges.iter().flat_map(|&(low, high)| low..=high)
    }

    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        let mut union = self.clone();
        for &(low, high) in &other.ranges {
            union.insert_range(low, high);
        }
        union
    }

    // ANCHOR: difference
    /// The UIDs in `self` that are not in `other`.
    #[must_use]
    pub fn difference(&self, other: &Self) -> Self {
        let mut remaining = Vec::new();
        for &(low, high) in &self.ranges {
            // `next` is the first UID of this range not yet covered by `other`.
            let mut next = u64::from(low);
            let overlapping = other
                .ranges
                .iter()
                .filter(|&&(start, end)| end >= low && start <= high);
            for &(start, end) in overlapping {
                if u64::from(start) > next {
                    remaining.push((to_uid(next), start - 1));
                }
                next = next.max(u64::from(end) + 1);
            }
            if next <= u64::from(high) {
                remaining.push((to_uid(next), high));
            }
        }
        Self { ranges: remaining }
    }
    // ANCHOR_END: difference

    /// Splits the set into sets of at most `size` UIDs, ascending. Reverse
    /// the result to fetch newest first.
    #[must_use]
    pub fn chunks(&self, size: usize) -> Vec<Self> {
        let size = u64::try_from(size.max(1)).unwrap_or(u64::MAX);
        let mut chunks = Vec::new();
        let mut current = Self::new();
        let mut room = size;
        for &(low, high) in &self.ranges {
            let mut next = u64::from(low);
            while next <= u64::from(high) {
                let end = (next + room - 1).min(u64::from(high));
                current.ranges.push((to_uid(next), to_uid(end)));
                room -= end - next + 1;
                next = end + 1;
                if room == 0 {
                    chunks.push(std::mem::take(&mut current));
                    room = size;
                }
            }
        }
        if !current.is_empty() {
            chunks.push(current);
        }
        chunks
    }
}

/// A value already bounded by a `u32` range end; the fallback never runs.
fn to_uid(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

impl FromIterator<u32> for UidSet {
    fn from_iter<I: IntoIterator<Item = u32>>(uids: I) -> Self {
        let mut set = Self::new();
        set.extend(uids);
        set
    }
}

impl Extend<u32> for UidSet {
    fn extend<I: IntoIterator<Item = u32>>(&mut self, uids: I) {
        for uid in uids {
            self.insert(uid);
        }
    }
}
