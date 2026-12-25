use super::check_id;

#[test]
fn check_id_refuses_ids_that_cannot_name_a_record() {
    let bad = Err("bad-id".to_string());
    for (id, expected) in [
        ("wo-1", Ok(())),
        (".hidden", bad.clone()),
        ("a.b", Ok(())),
        ("", bad.clone()),
        ("a/b", bad.clone()),
        ("a\\b", bad.clone()),
        ("a\0b", bad.clone()),
        ("a\nb", bad.clone()),
        ("a\rb", bad.clone()),
        ("..", bad.clone()),
        ("a..b", Ok(())),
        (&"a".repeat(128), Ok(())),
        (&"a".repeat(129), bad.clone()),
        (".x", bad.clone()),
        ("é", bad.clone()),
        ("a b", bad),
        ("A_Z-0.9", Ok(())),
    ] {
        assert_eq!(check_id(id).map_err(|refusal| refusal.rule), expected, "id {id:?}");
    }
}
