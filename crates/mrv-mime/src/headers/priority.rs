/// A message's priority, with Thunderbird's `nsMsgPriority` values so they can
/// be stored and compared as numbers (`messages.priority`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Lowest = 2,
    Low = 3,
    Normal = 4,
    High = 5,
    Highest = 6,
}

impl Priority {
    // ANCHOR: priority_from_header
    /// Reads `Priority` or `X-Priority` the way Thunderbird's
    /// `NS_MsgGetPriorityFromString` does: a digit 1–5 anywhere wins, then
    /// the words, longest first so "Highest" isn't read as "High". Anything
    /// else is Normal. One deliberate difference: Thunderbird tests "Urgent"
    /// before "Non-urgent", so "Non-urgent" reads as High there; here it is Low.
    #[must_use]
    pub fn from_header(value: &str) -> Self {
        const DIGITS: [(char, Priority); 5] = [
            ('1', Priority::Highest),
            ('2', Priority::High),
            ('3', Priority::Normal),
            ('4', Priority::Low),
            ('5', Priority::Lowest),
        ];
        const WORDS: [(&str, Priority); 7] = [
            ("highest", Priority::Highest),
            ("non-urgent", Priority::Low),
            ("high", Priority::High),
            ("urgent", Priority::High),
            ("normal", Priority::Normal),
            ("lowest", Priority::Lowest),
            ("low", Priority::Low),
        ];
        if let Some((_, p)) = DIGITS.iter().find(|(d, _)| value.contains(*d)) {
            return *p;
        }
        let lower = value.to_ascii_lowercase();
        WORDS
            .iter()
            .find(|(word, _)| lower.contains(word))
            .map_or(Priority::Normal, |(_, p)| *p)
    }
    // ANCHOR_END: priority_from_header
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_come_first() {
        assert_eq!(Priority::from_header("1 (Highest)"), Priority::Highest);
        assert_eq!(Priority::from_header("5 (Lowest)"), Priority::Lowest);
        assert_eq!(Priority::from_header("Low 2"), Priority::High);
    }

    #[test]
    fn words_match_longest_first() {
        assert_eq!(Priority::from_header("Highest"), Priority::Highest);
        assert_eq!(Priority::from_header("high"), Priority::High);
        assert_eq!(Priority::from_header("Urgent"), Priority::High);
        assert_eq!(Priority::from_header("LOWEST"), Priority::Lowest);
        assert_eq!(Priority::from_header("Non-Urgent"), Priority::Low);
    }

    #[test]
    fn anything_else_is_normal() {
        assert_eq!(Priority::from_header("whenever"), Priority::Normal);
        assert_eq!(Priority::from_header(""), Priority::Normal);
    }
}
