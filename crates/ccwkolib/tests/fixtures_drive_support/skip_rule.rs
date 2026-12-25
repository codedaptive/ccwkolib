use serde_json::Value;

fn name(case: &Value) -> &str { case["name"].as_str().unwrap() }
fn area(case: &Value) -> &str { case["area"].as_str().unwrap() }
fn operation(case: &Value) -> &str { case["input"]["operation"].as_str().unwrap() }
type Rule = (Option<&'static str>, fn(&Value) -> bool);

pub fn skip_rule(case: &Value) -> Option<&'static str> {
    let rules: [Rule; 13] = [
        (Some("owner: wuji"), |c| c["owner"] == "wuji"),
        (Some("pre_change"), |c| c["pre_change"] == true),
        (Some("disagreement rejected by spec"), |c| matches!(name(c),
            "sets_end_during_release_dan2x" | "sets_end_set_is_repeatable_dan2x" |
            "cut_recut_keeps_closed_prior_goal_and_done_dan2x" |
            "cut_recut_keeps_open_prior_goal_and_done_dan2x" | "clean_failure_leaves_order_open_dan2x" |
            "sets_end_absent_set_creates_nothing_dan2x" | "records_show_unknown_id_refused_dan2x")),
        (None, |c| area(c) == "scope-gaps" || name(c).starts_with("cut_refuses_") || matches!(name(c),
            "repeated_join_refused" | "delayed_removal_close_with_kept_folder" |
            "omitted_partner_revision_read_back" | "remove_joined_without_remote_refused_dan2x")),
        (None, super::is_store_case),
        (Some("usage errors are ccwko's (SPEC section 9a)"), |c| name(c) == "sets_end_refuses_members_dan2x"),
        (Some("covered by the store contract suite (SPEC section 5 rule 4)"), |c| name(c) == "stopped_batch_returns_completed"),
        (Some("error cause and message are Wuji's op-log display, not in SPEC section 5 rule 4"), |c| matches!(name(c),
            "stopped_batch_cause_is_reachable" | "stopped_batch_message_is_error_message")),
        (Some("unimplemented: partners (SPEC section 7)"), |c| area(c) == "partners" || operation(c) == "partner_side"),
        (Some("concurrency is OPEN (SPEC section 11)"), |c| name(c) == "records_write_is_atomic_two_writers_dan2x"),
        (Some("unimplemented: open work-order list (SPEC section 9a)"), |c| name(c) == "open_list_excludes_closed_dan2x"),
        (Some("Dan's separate open and closed files (SPEC section 3)"), |c| matches!(name(c),
            "retire_open_record_replaces_earlier_closed_dan1x" | "retire_open_record_replaces_earlier_closed_dan2x" |
            "retire_open_record_vanishes_after_save_dan1x" | "retire_open_record_vanishes_after_save_dan2x")),
        (Some("execution owned by Dan or Wuji (spec section 1)"), |c| name(c).starts_with("remove_") ||
            name(c).starts_with("clean_") || matches!(name(c),
                "cut_partner_conflict_leaves_no_record_dan2x" | "join_explicit_non_join_dan1x" |
                "cut_failed_first_cut_leaves_no_record_dan2x" | "cut_failed_first_cut_record_already_gone_dan2x" |
                "cut_interrupted_after_folder_keeps_record_dan2x" |
                "records_moved_group_leaves_order_unjoined_dan2x")),
    ];
    for (rule, matches) in rules {
        if matches(case) { return rule; }
    }
    panic!("unclassified fixture {}", name(case));
}
