use super::*;

fn count(text: &str) -> usize {
    count_code_lines(text, Lang::Rust)
}

#[test]
fn skips_blank_lines() {
    assert_eq!(count("fn a() {}\n\n   \nfn b() {}\n"), 2);
}

#[test]
fn skips_line_comments_including_doc_comments() {
    assert_eq!(count("// note\n/// doc\n//! crate doc\nlet x = 1;\n"), 1);
}

#[test]
fn skips_block_comments_across_lines() {
    let text = "/* start\n still comment\n end */\nlet x = 1;\n";
    assert_eq!(count(text), 1);
}

#[test]
fn counts_code_before_or_after_a_comment() {
    assert_eq!(count("let x = 1; // why\n"), 1);
    assert_eq!(count("/* lead */ let y = 2;\n"), 1);
    assert_eq!(count("/* only */\n"), 0);
}

#[test]
fn code_after_a_block_comment_ends_counts() {
    assert_eq!(count("/* a\n b */ let z = 3;\n"), 1);
}

#[test]
fn attributes_are_code() {
    assert_eq!(count("#[derive(Debug)]\nstruct A;\n"), 2);
}

#[test]
fn languages_by_file_name() {
    assert_eq!(Lang::from_file_name("store.rs"), Some(Lang::Rust));
    assert_eq!(Lang::from_file_name("app.tsx"), Some(Lang::TypeScript));
    assert_eq!(Lang::from_file_name("query.ts"), Some(Lang::TypeScript));
    assert_eq!(Lang::from_file_name("vite-env.d.ts"), None);
    assert_eq!(Lang::from_file_name("theme.css"), None);
}
