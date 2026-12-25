use super::record_file_name::record_file_name;
use super::StoreErrorKind;

#[test]
fn names_a_record_file_or_refuses_the_id() {
    let cases = [
        ("wo-1", Some("wo-1.json")),
        (".hidden", Some(".hidden.json")),
        ("", None),
        ("a/b", None),
        ("a\\b", None),
        ("a\0b", None),
        ("a\nb", None),
        ("a\rb", None),
        ("..", None),
        ("a..b", None),
    ];
    for (id, expected) in cases {
        match (record_file_name(id), expected) {
            (Ok(name), Some(expected)) => assert_eq!(name, expected, "id {id:?}"),
            (Err(error), None) => {
                assert_eq!(error.kind, StoreErrorKind::Access, "id {id:?}");
                assert!(
                    error.reason.starts_with("bad-id: "),
                    "id {id:?}: {}",
                    error.reason
                );
            }
            (actual, _) => panic!("id {id:?}: expected {expected:?}, got {actual:?}"),
        }
    }
}
