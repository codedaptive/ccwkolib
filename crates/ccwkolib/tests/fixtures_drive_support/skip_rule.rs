use serde_json::Value;

fn name(case: &Value) -> &str { case["name"].as_str().unwrap() }
fn area(case: &Value) -> &str { case["area"].as_str().unwrap() }
fn operation(case: &Value) -> &str { case["input"]["operation"].as_str().unwrap() }
type Rule = (Option<&'static str>, fn(&Value) -> bool);

pub fn skip_rule(case: &Value) -> Option<&'static str> {
    let rules: [Rule; 9] = [
        (Some("owner: wuji"), |c| c["owner"] == "wuji"),
        (Some("pre_change"), |c| c["pre_change"] == true),
        (Some("disagreement rejected by spec"), |c| matches!(name(c),
            "sets_end_during_release_dan2x" | "sets_end_set_is_repeatable_dan2x" |
            "cut_recut_keeps_closed_prior_goal_and_done_dan2x" |
            "cut_recut_keeps_open_prior_goal_and_done_dan2x" | "clean_failure_leaves_order_open_dan2x")),
        (None, |c| area(c) == "scope-gaps" || name(c).starts_with("cut_refuses_") || matches!(name(c),
            "repeated_join_refused" | "delayed_removal_close_with_kept_folder" |
            "omitted_partner_revision_read_back" | "remove_joined_without_remote_refused_dan2x")),
        (Some("unimplemented: interrupted-recovery"), |c| area(c) == "interrupted-recovery"),
        (Some("unimplemented: landing sets"), |c| matches!(operation(c), "zone_set" | "set-end") ||
            name(c).starts_with("join_refuses_") || name(c) == "join_preserves_resolved_partner_order_dan2x"),
        (Some("unimplemented: partners beyond section 4"), |c| area(c) == "partners" || operation(c) == "partner_side"),
        (Some("unimplemented: store"), |c| name(c).starts_with("records_") || name(c).starts_with("retire_") ||
            name(c).starts_with("cut_recut_") || name(c).starts_with("cut_record_") || name(c).starts_with("cut_failed_") ||
            name(c) == "cut_interrupted_after_folder_keeps_record_dan2x" ||
            matches!(operation(c), "record_clean_result" | "record_folder_removed" | "list")),
        (Some("execution owned by Dan or Wuji (spec section 1)"), |c| name(c).starts_with("remove_") ||
            name(c).starts_with("clean_") || matches!(name(c), "cut_partner_conflict_leaves_no_record_dan2x" | "join_explicit_non_join_dan1x")),
    ];
    for (rule, matches) in rules {
        if matches(case) { return rule; }
    }
    panic!("unclassified fixture {}", name(case));
}
