//! Cutting a set into fetch batches, from the bottom or from the top.
use super::UidSet;

impl UidSet {
    /// Splits the set into sets of at most `size` UIDs, ascending; only
    /// the last may be short.
    #[must_use]
    pub fn chunks(&self, size: usize) -> Vec<Self> {
        let size = chunk_size(size);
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

    // ANCHOR: chunks_descending
    /// Splits the set into sets of at most `size` UIDs, the highest UIDs
    /// first, so the newest messages fill the first batch and only the last
    /// batch (the oldest mail) may be short.
    #[must_use]
    pub fn chunks_descending(&self, size: usize) -> Vec<Self> {
        let size = chunk_size(size);
        let mut chunks = Vec::new();
        let mut current = Self::new();
        let mut room = size;
        for &(low, high) in self.ranges.iter().rev() {
            let mut next = u64::from(high);
            while next >= u64::from(low) {
                let start = (next + 1).saturating_sub(room).max(u64::from(low));
                current.ranges.insert(0, (to_uid(start), to_uid(next)));
                room -= next - start + 1;
                if room == 0 {
                    chunks.push(std::mem::take(&mut current));
                    room = size;
                }
                if start == 0 {
                    break;
                }
                next = start - 1;
            }
        }
        if !current.is_empty() {
            chunks.push(current);
        }
        chunks
    }
    // ANCHOR_END: chunks_descending
}

fn chunk_size(size: usize) -> u64 {
    u64::try_from(size.max(1)).unwrap_or(u64::MAX)
}

/// A value already bounded by a `u32` range end; the fallback never runs.
pub(super) fn to_uid(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
