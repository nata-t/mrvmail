use serde::{Deserialize, Serialize};

// ANCHOR: view_options
/// How a view orders and groups its rows. The defaults are Panorama's
/// (`LiveView.h`): newest first, not threaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub struct ViewOptions {
    pub sort: SortColumn,
    pub descending: bool,
    pub grouping: Grouping,
}

/// `nsILiveView::SortColumn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub enum SortColumn {
    Date,
    Subject,
    Sender,
    Recipients,
    /// Unread first when ascending.
    ReadFlag,
    /// Starred first when ascending.
    MarkedFlag,
}

/// `nsILiveView::Grouping`. `GroupedBySort` only works with `Date`,
/// `Subject`, `Sender` and `Recipients`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
pub enum Grouping {
    Unthreaded,
    Threaded,
    GroupedBySort,
}
// ANCHOR_END: view_options

impl Default for ViewOptions {
    fn default() -> Self {
        Self {
            sort: SortColumn::Date,
            descending: true,
            grouping: Grouping::Unthreaded,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_view_options_match_panorama() {
        insta::assert_json_snapshot!(ViewOptions::default());
    }

    #[test]
    fn view_option_enums_serialize_by_name() {
        insta::assert_json_snapshot!((
            [SortColumn::Date, SortColumn::Subject, SortColumn::Sender],
            [
                SortColumn::Recipients,
                SortColumn::ReadFlag,
                SortColumn::MarkedFlag
            ],
            [
                Grouping::Unthreaded,
                Grouping::Threaded,
                Grouping::GroupedBySort
            ],
        ));
    }
}
