use mrv_types::MessageFlags;

// ANCHOR: maildir_flags
/// The flags in a maildir file name's info part, `…:2,FRS`. Maildir letters
/// map to Thunderbird's flags: `S` (seen) is Read, `R` Replied, `F` (flagged)
/// Marked and `P` (passed) Forwarded. `D` (draft) and `T` (trashed) have no
/// message flag and are ignored. Some tools on file systems that forbid `:`
/// write `;2,` or `!2,` instead, so those are accepted too.
#[must_use]
pub fn flags_from_file_name(name: &str) -> MessageFlags {
    let Some(info) = [":2,", ";2,", "!2,"]
        .iter()
        .find_map(|marker| name.rsplit_once(marker).map(|(_, info)| info))
    else {
        return MessageFlags::empty();
    };
    info.chars().fold(MessageFlags::empty(), |flags, letter| {
        flags
            | match letter {
                'S' => MessageFlags::READ,
                'R' => MessageFlags::REPLIED,
                'F' => MessageFlags::MARKED,
                'P' => MessageFlags::FORWARDED,
                _ => MessageFlags::empty(),
            }
    })
}
// ANCHOR_END: maildir_flags

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_each_letter() {
        assert_eq!(flags_from_file_name("1.M1.host:2,S"), MessageFlags::READ);
        assert_eq!(
            flags_from_file_name("1.M1.host:2,FPRS"),
            MessageFlags::MARKED
                | MessageFlags::FORWARDED
                | MessageFlags::REPLIED
                | MessageFlags::READ
        );
    }

    #[test]
    fn unknown_letters_and_no_info_give_no_flags() {
        assert_eq!(
            flags_from_file_name("1.M1.host:2,DTa"),
            MessageFlags::empty()
        );
        assert_eq!(flags_from_file_name("1.M1.host"), MessageFlags::empty());
        assert_eq!(flags_from_file_name("1.M1.host:1,S"), MessageFlags::empty());
    }

    #[test]
    fn other_separators_are_accepted() {
        assert_eq!(flags_from_file_name("1.M1.host;2,S"), MessageFlags::READ);
        assert_eq!(flags_from_file_name("1.M1.host!2,R"), MessageFlags::REPLIED);
    }
}
