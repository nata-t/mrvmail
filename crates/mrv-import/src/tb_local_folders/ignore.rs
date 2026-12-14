// Ported from Thunderbird's nsMsgLocalStoreUtils::nsShouldIgnoreFile
// (mailnews/local/src/nsMsgLocalStoreUtils.cpp), MPL-2.0.

/// Files Thunderbird keeps next to its mbox folders that aren't folders:
/// filters, logs, POP state, feed data. Compared ignoring case.
const NOT_FOLDERS: [&str; 19] = [
    "msgfilterrules.dat",
    "rules.dat",
    "filterlog.html",
    "junklog.html",
    "rulesbackup.dat",
    "popstate.dat",
    "sort.dat",
    "mailfilt.log",
    "filters.js",
    "feeds.json",
    "feeds.json.tmp",
    "feeds.json.backup",
    "feeds.json.corrupt",
    "feeditems.json",
    "feeditems.json.tmp",
    "feeditems.json.backup",
    "feeditems.json.corrupt",
    "feeds.rdf",
    "feeditems.rdf",
];

/// Endings that mark summaries, subfolder directories and other non-mbox
/// files. Compared exactly, as Thunderbird does.
const NOT_FOLDER_SUFFIXES: [&str; 5] = [".snm", ".toc", ".mozmsgs", ".sbd", ".msf"];

// ANCHOR: should_ignore_file
/// Whether a file in a Local Folders directory is not an mbox folder.
#[must_use]
pub fn should_ignore_file(name: &str) -> bool {
    name.is_empty()
        || name.starts_with(['.', '#'])
        || name.ends_with('~')
        || NOT_FOLDERS.iter().any(|n| name.eq_ignore_ascii_case(n))
        || NOT_FOLDER_SUFFIXES.iter().any(|s| name.ends_with(s))
        || name.starts_with("feeditems_error")
}
// ANCHOR_END: should_ignore_file

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mbox_names_are_kept() {
        for name in ["Inbox", "Unsent Messages", "Archives", "2020", "Work%2FOld"] {
            assert!(!should_ignore_file(name), "{name}");
        }
    }

    #[test]
    fn thunderbirds_own_files_are_ignored() {
        let names = [
            "",
            ".hidden",
            "#tmp",
            "Inbox~",
            "msgFilterRules.dat",
            "popstate.dat",
            "Inbox.msf",
            "Inbox.sbd",
            "x.snm",
            "x.toc",
            "x.mozmsgs",
            "feeds.json",
            "FEEDITEMS.RDF",
            "feeditems_error.log",
        ];
        for name in names {
            assert!(should_ignore_file(name), "{name}");
        }
    }

    #[test]
    fn suffixes_are_case_sensitive_like_thunderbird() {
        assert!(!should_ignore_file("Inbox.MSF"));
    }
}
