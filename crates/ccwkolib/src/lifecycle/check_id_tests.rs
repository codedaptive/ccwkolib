use super::check_id;

#[test]
fn check_id_refuses_ids_that_cannot_name_a_record() {
    let bad = Err("bad-id".to_string());
    for (id, expected) in [
        ("wo-1", Ok(())),
        (".hidden", Ok(())),
        ("a.b", Ok(())),
        ("", bad.clone()),
        ("a/b", bad.clone()),
        ("a\\b", bad.clone()),
        ("a\0b", bad.clone()),
        ("a\nb", bad.clone()),
        ("a\rb", bad.clone()),
        ("..", bad.clone()),
        ("a..b", bad),
    ] {
        assert_eq!(check_id(id).map_err(|refusal| refusal.rule), expected, "id {id:?}");
    }
}
