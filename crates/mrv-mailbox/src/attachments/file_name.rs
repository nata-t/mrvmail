//! Attachment names made safe to use as one file name, after Firefox's
//! `DownloadPaths.sanitize`, which `AttachmentInfo.sys.mjs` calls.

/// Longest file name Linux file systems take, in bytes.
pub const MAX_NAME_BYTES: usize = 255;

/// The name used when nothing of the original is left (Thunderbird's).
pub const FALLBACK_NAME: &str = "attachment";

// ANCHOR: safe_file_name
/// One path component from an attachment's name: path separators become
/// `_`, control characters go, runs of white space become one space, and
/// leading or trailing dots and spaces go (no hidden files, no `..`). The
/// result is cut to [`MAX_NAME_BYTES`], keeping the extension.
#[must_use]
pub fn safe_file_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '/' | '\\' => out.push('_'),
            c if c.is_whitespace() => {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            }
            c if c.is_control() || is_bidi_control(c) => {}
            c => out.push(c),
        }
    }
    let trimmed = out.trim_matches(|c| c == ' ' || c == '.');
    if trimmed.is_empty() {
        return FALLBACK_NAME.to_owned();
    }
    truncate_keeping_extension(trimmed, MAX_NAME_BYTES)
}
// ANCHOR_END: safe_file_name

/// Characters that can make `exe.txt` display as `txt.exe`.
fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// `report.tar.gz` → (`report`, `.tar.gz`); `notes` → (`notes`, empty).
/// A compressed tarball keeps both extensions, as `DownloadPaths` does.
#[must_use]
pub fn split_base_and_extension(name: &str) -> (&str, &str) {
    let Some(dot) = name.rfind('.').filter(|&i| i > 0) else {
        return (name, "");
    };
    let (base, ext) = name.split_at(dot);
    let compressed = [".gz", ".bz2", ".xz", ".zst", ".z"]
        .iter()
        .any(|c| ext.eq_ignore_ascii_case(c));
    if compressed && let Some(inner) = base.rfind('.').filter(|&i| i > 0 && base.len() - i <= 4) {
        return name.split_at(inner);
    }
    (base, ext)
}

fn truncate_keeping_extension(name: &str, max: usize) -> String {
    if name.len() <= max {
        return name.to_owned();
    }
    let (base, ext) = split_base_and_extension(name);
    let ext = if ext.len() < max / 2 { ext } else { "" };
    let mut end = max - ext.len();
    while !base.is_char_boundary(end.min(base.len())) {
        end -= 1;
    }
    format!("{}{ext}", &base[..end.min(base.len())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators_controls_and_dots() {
        for (raw, safe) in [
            ("report.pdf", "report.pdf"),
            ("../../etc/passwd", "_.._etc_passwd"),
            ("a\\b/c.txt", "a_b_c.txt"),
            ("bell\u{7}\u{0}.txt", "bell.txt"),
            ("  .hidden  ", "hidden"),
            ("two\t\n words.doc", "two words.doc"),
            ("invoice\u{202e}fdp.exe", "invoicefdp.exe"),
            ("...", FALLBACK_NAME),
            ("", FALLBACK_NAME),
        ] {
            assert_eq!(safe_file_name(raw), safe, "{raw:?}");
        }
    }

    #[test]
    fn long_names_keep_their_extension_and_char_boundaries() {
        let long = format!("{}.pdf", "é".repeat(200));
        let safe = safe_file_name(&long);
        assert!(safe.len() <= MAX_NAME_BYTES, "{}", safe.len());
        assert!(safe.ends_with("é.pdf"), "{safe}");
    }

    #[test]
    fn splits_extensions() {
        assert_eq!(split_base_and_extension("a.tar.gz"), ("a", ".tar.gz"));
        assert_eq!(split_base_and_extension("a.b.txt"), ("a.b", ".txt"));
        assert_eq!(split_base_and_extension("notes"), ("notes", ""));
        assert_eq!(split_base_and_extension(".gz"), (".gz", ""));
        assert_eq!(
            split_base_and_extension("photo.backup.gz"),
            ("photo.backup", ".gz")
        );
    }
}
