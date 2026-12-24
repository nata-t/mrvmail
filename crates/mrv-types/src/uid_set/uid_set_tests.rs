use super::*;

fn set(text: &str) -> UidSet {
    UidSet::parse_sequence_set(text).unwrap()
}

#[test]
fn inserting_merges_overlapping_and_touching_ranges() {
    let mut uids = UidSet::new();
    uids.insert_range(10, 12);
    uids.insert_range(1, 3);
    uids.insert(5);
    assert_eq!(uids.ranges(), &[(1, 3), (5, 5), (10, 12)]);
    uids.insert(4); // touches 1:3 and 5
    assert_eq!(uids.ranges(), &[(1, 5), (10, 12)]);
    uids.insert_range(13, 6); // reversed, bridges the gap
    assert_eq!(uids.ranges(), &[(1, 13)]);
    uids.insert_range(1, 13); // already there
    assert_eq!(uids.ranges(), &[(1, 13)]);
}

#[test]
fn uid_zero_is_skipped_and_u32_max_is_fine() {
    let mut uids = UidSet::new();
    uids.insert(0);
    assert!(uids.is_empty());
    uids.insert_range(0, 2);
    assert_eq!(uids.ranges(), &[(1, 2)]);
    uids.insert(u32::MAX);
    uids.insert(u32::MAX - 1);
    assert_eq!(uids.max(), Some(u32::MAX));
    assert_eq!(uids.len(), 4);
    assert_eq!(
        uids.difference(&UidSet::single(u32::MAX)).max(),
        Some(u32::MAX - 1)
    );
}

#[test]
fn contains_len_min_max_and_iter_agree() {
    let uids = set("3:5,9,20:21");
    assert!(uids.contains(3) && uids.contains(5) && uids.contains(9));
    assert!(!uids.contains(6) && !uids.contains(1) && !uids.contains(22));
    assert_eq!(uids.len(), 6);
    assert_eq!((uids.min(), uids.max()), (Some(3), Some(21)));
    assert_eq!(uids.iter().collect::<Vec<_>>(), vec![3, 4, 5, 9, 20, 21]);
    assert_eq!(UidSet::new().max(), None);
}

#[test]
fn union_and_difference() {
    let known = set("1:100");
    let vanished = set("5,10:20,100");
    let left = known.difference(&vanished);
    assert_eq!(left.to_sequence_set(), "1:4,6:9,21:99");
    assert_eq!(left.union(&vanished), known);
    assert_eq!(known.difference(&known), UidSet::new());
    assert_eq!(set("1:3").difference(&set("10:12")), set("1:3"));
    assert_eq!(set("5:8").difference(&set("1:10")), UidSet::new());
}

#[test]
fn chunks_cut_at_the_size_and_keep_order() {
    let uids = set("1:7,10,12:13");
    let chunks = uids.chunks(4);
    let texts: Vec<_> = chunks.iter().map(UidSet::to_sequence_set).collect();
    assert_eq!(texts, vec!["1:4", "5:7,10", "12:13"]);
    assert_eq!(uids.chunks(0).len(), 10, "size 0 behaves as 1");
    assert_eq!(UidSet::new().chunks(5), Vec::<UidSet>::new());
}

#[test]
fn sequence_set_round_trips_and_rejects_bad_input() {
    assert_eq!(set(" 7:3 , 1 ,5").to_sequence_set(), "1,3:7");
    assert_eq!(UidSet::single(9).to_string(), "9");
    assert_eq!(UidSet::new().to_sequence_set(), "");
    assert_eq!(
        UidSet::parse_sequence_set("  "),
        Err(UidSetParseError::Empty)
    );
    assert_eq!(
        UidSet::parse_sequence_set("1:*"),
        Err(UidSetParseError::Star)
    );
    assert_eq!(UidSet::parse_sequence_set("0"), Err(UidSetParseError::Zero));
    assert_eq!(
        UidSet::parse_sequence_set("1,x"),
        Err(UidSetParseError::NotANumber("x".into()))
    );
    assert!(matches!(
        UidSet::parse_sequence_set("99999999999"),
        Err(UidSetParseError::NotANumber(_))
    ));
}

#[test]
fn collects_from_an_iterator_of_uids() {
    let uids: UidSet = [5, 1, 2, 3, 9, 9].into_iter().collect();
    assert_eq!(uids.to_sequence_set(), "1:3,5,9");
}
