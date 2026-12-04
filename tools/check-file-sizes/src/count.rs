use std::path::Path;

/// Languages whose files are measured. Both use `//` and `/* */` comments;
/// a leading `#` is code in both (a Rust attribute, a TS private field).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Rust,
    TypeScript,
}

impl Lang {
    /// The language of a file name, or `None` for files we don't measure
    /// (including `.d.ts` declarations, which only describe other code).
    #[must_use]
    pub fn from_file_name(name: &str) -> Option<Self> {
        let path = Path::new(name);
        match path.extension()?.to_str()? {
            "rs" => Some(Self::Rust),
            "ts" | "tsx" if !is_declaration(path) => Some(Self::TypeScript),
            _ => None,
        }
    }
}

/// `vite-env.d.ts`: the stem `vite-env.d` has the extension `d`.
fn is_declaration(path: &Path) -> bool {
    let stem = path.file_stem().map(Path::new);
    stem.and_then(Path::extension).is_some_and(|ext| ext == "d")
}

// ANCHOR: count_code_lines
/// Lines that hold code: not blank, not only a comment. A line with code
/// and a trailing comment counts. Comment markers inside strings are not
/// recognized; that only ever undercounts, which is the safe direction.
#[must_use]
pub fn count_code_lines(text: &str, _lang: Lang) -> usize {
    let mut in_block = false;
    text.lines()
        .filter(|line| has_code(line.trim(), &mut in_block))
        .count()
}
// ANCHOR_END: count_code_lines

fn has_code(line: &str, in_block: &mut bool) -> bool {
    let mut rest = line;
    let mut found = false;
    while !rest.is_empty() {
        if *in_block {
            let Some(end) = rest.find("*/") else {
                return found;
            };
            *in_block = false;
            rest = rest[end + 2..].trim_start();
            continue;
        }
        if rest.starts_with("//") {
            return found;
        }
        if let Some(after) = rest.strip_prefix("/*") {
            *in_block = true;
            rest = after;
            continue;
        }
        found = true;
        rest = rest.find("/*").map_or("", |start| &rest[start..]);
    }
    found
}

#[cfg(test)]
#[path = "count_tests.rs"]
mod tests;
