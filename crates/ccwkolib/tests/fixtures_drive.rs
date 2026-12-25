mod fixtures_drive_support;

use std::path::Path;
use fixtures_drive_support::{load_cases, run_lifecycle, run_scope, skip_rule};

fn cases() -> Vec<serde_json::Value> {
    load_cases(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cases"))
}

#[test]
fn fixtures_match_the_library() {
    let cases = cases();
    let mut mismatches = Vec::new();
    let mut ran = 0;
    let mut skipped = 0;
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        if skip_rule(case).is_some() {
            skipped += 1;
            continue;
        }
        ran += 1;
        let result = std::panic::catch_unwind(|| {
            if case["area"] == "scope-gaps" { run_scope(case) } else { run_lifecycle(case) }
        });
        match result {
            Ok(errors) => mismatches.extend(errors.into_iter().map(|error| format!("{name}: {error}"))),
            Err(_) => mismatches.push(format!("{name}: fixture adapter panicked")),
        }
    }
    eprintln!("fixtures run: {ran}, skipped: {skipped}");
    if ran != 53 { mismatches.push(format!("run count: expected 53, got {ran}")); }
    if skipped != 110 { mismatches.push(format!("skip total: expected 110, got {skipped}")); }
    if ran + skipped != cases.len() { mismatches.push(format!("fixture total: ran {ran} + skipped {skipped} != {}", cases.len())); }
    if !mismatches.is_empty() { panic!("fixture mismatches:\n{}", mismatches.join("\n")); }
}

fn assert_skipped(rule: &str, count: usize, expected: &[&str]) {
    let mut actual: Vec<String> = cases().iter().filter(|case| skip_rule(case) == Some(rule))
        .map(|case| case["name"].as_str().unwrap().to_owned()).collect();
    actual.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(actual.len(), count, "{rule}");
    assert_eq!(actual, expected, "{rule}");
}

#[test]
fn skipped_owner_wuji() {
    assert_skipped("owner: wuji", 6, &[
        "membership_missing_partner_warns_before_cut_dan2x",
        "membership_missing_partner_warns_once_dan2x",
        "membership_named_unjoined_foreign_published_silent_dan2x",
        "membership_recut_reads_predecessor_partners_dan2x",
        "membership_retired_partner_warning_dan2x",
        "membership_torn_record_does_not_hide_warning_dan2x",
    ]);
}

#[test]
fn skipped_pre_change() {
    assert_skipped("pre_change", 6, &[
        "clean_join_removes_folder_and_closes_dan1x",
        "clean_refused_removal_at_join_stays_open_dan1x",
        "join_kept_folder_with_sync_warning_dan1x",
        "remove_joined_without_remote_reaches_removal_dan1x",
        "sets_end_during_release_dan1x",
        "sets_end_set_is_repeatable_dan1x",
    ]);
}

#[test]
fn skipped_side_rejected_by_spec() {
    assert_skipped("disagreement rejected by spec", 5, &[
        "clean_failure_leaves_order_open_dan2x",
        "cut_recut_keeps_closed_prior_goal_and_done_dan2x",
        "cut_recut_keeps_open_prior_goal_and_done_dan2x",
        "sets_end_during_release_dan2x",
        "sets_end_set_is_repeatable_dan2x",
    ]);
}

#[test]
fn skipped_until_interrupted_recovery_exists() {
    assert_skipped("unimplemented: interrupted-recovery", 3, &[
        "stopped_batch_cause_is_reachable",
        "stopped_batch_message_is_error_message",
        "stopped_batch_returns_completed",
    ]);
}

#[test]
fn skipped_until_landing_sets_exist() {
    assert_skipped("unimplemented: landing sets", 8, &[
        "join_preserves_resolved_partner_order_dan2x",
        "join_refuses_changed_members_dan2x",
        "join_refuses_ended_set_dan2x",
        "join_refuses_renamed_set_dan2x",
        "partner_order_kept_dan2x",
        "sets_end_absent_set_creates_nothing_dan2x",
        "sets_end_refuses_members_dan2x",
        "sets_replacement_set_kept_dan2x",
    ]);
}

#[test]
fn skipped_until_partners_beyond_section_4_exist() {
    assert_skipped("unimplemented: partners beyond section 4", 20, &[
        "base_without_partners_kept",
        "bases_on_other_kind_not_recorded",
        "bases_read_after_unrelated_values",
        "both_bases_unreadable_reports_before",
        "failed_join_bases_recorded",
        "first_of_repeated_bases_taken",
        "intended_join_bases_recorded",
        "join_outcome_bases_recorded",
        "join_with_only_unrelated_values_not_recorded",
        "join_without_values_not_recorded",
        "observed_revision_is_opaque_text",
        "only_base_after_not_recorded",
        "only_base_before_not_recorded",
        "partner_merge_is_base_and_boundary_dan2x",
        "partner_order_kept",
        "partner_work_order_is_carried",
        "partners_available_request_identity_dan2x",
        "partners_missing_request_uses_group_dan2x",
        "torn_base_before_unreadable",
        "wrong_shape_base_after_unreadable",
    ]);
}

#[test]
fn skipped_until_the_store_exists() {
    assert_skipped("unimplemented: store", 42, &[
        "clean_absent_keeps_folder_dan2x",
        "clean_failed_keeps_folder_dan2x",
        "clean_not_started_keeps_folder_dan2x",
        "clean_refused_keeps_folder_dan2x",
        "clean_result_saved_in_closed_record_dan2x",
        "clean_result_saved_in_open_record_dan2x",
        "cut_failed_first_cut_leaves_no_record_dan2x",
        "cut_failed_first_cut_record_already_gone_dan2x",
        "cut_failed_transition_keeps_prior_bytes_dan2x",
        "cut_interrupted_after_folder_keeps_record_dan2x",
        "cut_record_fields_dan1x",
        "cut_record_fields_dan2x",
        "cut_recut_cannot_move_group_folder_gone_dan2x",
        "cut_recut_cannot_move_group_folder_present_dan2x",
        "cut_recut_cannot_replace_record_folder_present_dan2x",
        "cut_recut_refuses_partial_prior_dan2x",
        "open_list_excludes_closed_dan2x",
        "records_access_error_is_raised_dan2x",
        "records_join_keeps_record_in_place_dan2x",
        "records_join_with_sync_warning_keeps_record_in_place_dan2x",
        "records_missing_record_reads_default_dan2x",
        "records_moved_group_leaves_order_unjoined_dan2x",
        "records_present_record_ignores_default_dan2x",
        "records_show_unknown_id_refused_dan2x",
        "records_torn_record_is_skipped_dan2x",
        "records_torn_single_read_is_raised_dan2x",
        "records_write_is_atomic_dan2x",
        "records_write_is_atomic_two_writers_dan2x",
        "remove_after_close_keeps_original_time_and_reason_dan2x",
        "retire_access_error_with_open_record_is_raised_dan1x",
        "retire_access_error_with_open_record_is_raised_dan2x",
        "retire_access_error_without_record_is_raised_dan1x",
        "retire_access_error_without_record_is_raised_dan2x",
        "retire_close_records_time_and_actor_dan2x",
        "retire_close_with_kept_folder_still_closes_dan2x",
        "retire_failed_transition_keeps_prior_bytes_dan2x",
        "retire_open_record_replaces_earlier_closed_dan1x",
        "retire_open_record_replaces_earlier_closed_dan2x",
        "retire_open_record_vanishes_after_save_dan1x",
        "retire_open_record_vanishes_after_save_dan2x",
        "retire_second_close_keeps_saved_record_dan1x",
        "retire_second_close_keeps_saved_record_dan2x",
    ]);
}

#[test]
fn skipped_execution_owned_by_dan_or_wuji() {
    assert_skipped("execution owned by Dan or Wuji (spec section 1)", 20, &[
        "clean_join_leaves_build_output_dan2x",
        "clean_success_closes_order_dan2x",
        "cut_partner_conflict_leaves_no_record_dan2x",
        "join_explicit_non_join_dan1x",
        "remove_dropped_folder_closes_record_dan2x",
        "remove_dropped_unique_work_preserved_before_close_dan2x",
        "remove_failed_preservation_keeps_order_open_dan2x",
        "remove_failed_removal_keeps_record_dan2x",
        "remove_forced_unique_work_preserved_before_close_dan2x",
        "remove_missing_folder_forced_closes_record_dan2x",
        "remove_no_own_work_needs_no_preservation_dan2x",
        "remove_present_folder_closes_record_dan2x",
        "remove_refused_drop_of_missing_folder_dan2x",
        "remove_refused_drop_without_reason_dan2x",
        "remove_refused_folder_missing_dan2x",
        "remove_refused_record_without_folder_dan2x",
        "remove_refused_unsaved_changes_dan2x",
        "remove_unique_work_preserved_before_close_dan2x",
        "remove_unique_work_without_remote_keeps_order_open_dan2x",
        "remove_work_already_remote_needs_no_preservation_dan2x",
    ]);
}
