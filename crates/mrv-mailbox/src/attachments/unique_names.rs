use super::{safe_file_name, split_base_and_extension};

// ANCHOR: unique_file_names
/// A file name for each attachment, numbering names that would collide,
/// ignoring case: `a.pdf`, `A.pdf` → `a.pdf`, `A(1).pdf`. A port of
/// `AttachmentInfo.#uniqueFilenames`: a new number also skips names another
/// attachment has, so `a.pdf, a.pdf, a(1).pdf` → `a.pdf, a(2).pdf, a(1).pdf`.
#[must_use]
pub fn unique_file_names<S: AsRef<str>>(names: &[S]) -> Vec<String> {
    let safe: Vec<String> = names.iter().map(|n| safe_file_name(n.as_ref())).collect();
    let reserved: std::collections::HashSet<String> =
        safe.iter().map(|n| n.to_lowercase()).collect();
    let mut used = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(safe.len());
    for name in safe {
        let mut filename = name.clone();
        if used.contains(&filename.to_lowercase()) {
            let (base, ext) = split_base_and_extension(&name);
            let mut i = 1;
            while reserved.contains(&filename.to_lowercase())
                || used.contains(&filename.to_lowercase())
            {
                filename = format!("{base}({i}){ext}");
                i += 1;
            }
        }
        used.insert(filename.to_lowercase());
        out.push(filename);
    }
    out
}
// ANCHOR_END: unique_file_names

#[cfg(test)]
mod tests {
    use super::unique_file_names;

    #[test]
    fn numbers_collisions_ignoring_case() {
        assert_eq!(
            unique_file_names(&["a.pdf", "A.pdf", "b.txt", "a.pdf"]),
            ["a.pdf", "A(1).pdf", "b.txt", "a(2).pdf"]
        );
    }

    #[test]
    fn skips_names_other_attachments_have() {
        assert_eq!(
            unique_file_names(&["a.pdf", "a.pdf", "a(1).pdf"]),
            ["a.pdf", "a(2).pdf", "a(1).pdf"]
        );
        assert_eq!(
            unique_file_names(&["r.tar.gz", "r.tar.gz"]),
            ["r.tar.gz", "r(1).tar.gz"]
        );
    }

    #[test]
    fn empty_names_share_the_fallback() {
        assert_eq!(unique_file_names(&["", "/"]), ["attachment", "_"]);
        assert_eq!(
            unique_file_names(&["", ""]),
            ["attachment", "attachment(1)"]
        );
    }
}
