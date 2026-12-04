use std::path::Path;

/// Source files, from plan/foundations/01-rules-for-agents.md §4.
pub const SOURCE_LIMIT: usize = 200;
/// Test files get more room for fixtures and cases.
pub const TEST_LIMIT: usize = 300;

/// The limit for a file: tests are `*_tests.rs`, `*.test.ts(x)` or anything
/// under a `tests/` folder.
#[must_use]
pub fn limit_for(path: &Path) -> usize {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let is_test_name = name.ends_with("_tests.rs") || name.contains(".test.");
    let in_tests_dir = path.components().any(|part| part.as_os_str() == "tests");
    if is_test_name || in_tests_dir {
        TEST_LIMIT
    } else {
        SOURCE_LIMIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_get_the_test_limit() {
        assert_eq!(
            limit_for(Path::new("crates/a/src/store_tests.rs")),
            TEST_LIMIT
        );
        assert_eq!(
            limit_for(Path::new("apps/desktop/src/x/x.test.tsx")),
            TEST_LIMIT
        );
        assert_eq!(limit_for(Path::new("crates/a/tests/open.rs")), TEST_LIMIT);
    }

    #[test]
    fn everything_else_gets_the_source_limit() {
        assert_eq!(limit_for(Path::new("crates/a/src/store.rs")), SOURCE_LIMIT);
        assert_eq!(
            limit_for(Path::new("apps/desktop/src/app/app.tsx")),
            SOURCE_LIMIT
        );
    }
}
