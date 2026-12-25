use serde_json::Value;

pub fn is_store_case(case: &Value) -> bool {
    matches!(case["name"].as_str().unwrap(),
        "partner_order_kept_dan2x" |
        "sets_replacement_set_kept_dan2x" |
        "records_present_record_ignores_default_dan2x" |
        "join_refuses_ended_set_dan2x" |
        "join_refuses_changed_members_dan2x" |
        "join_refuses_renamed_set_dan2x" |
        "join_preserves_resolved_partner_order_dan2x" |
        "cut_failed_transition_keeps_prior_bytes_dan2x" |
        "cut_record_fields_dan1x" |
        "cut_record_fields_dan2x" |
        "cut_recut_cannot_move_group_folder_gone_dan2x" |
        "cut_recut_cannot_move_group_folder_present_dan2x" |
        "cut_recut_cannot_replace_record_folder_present_dan2x" |
        "cut_recut_refuses_partial_prior_dan2x" |
        "open_list_excludes_closed_dan2x" |
        "records_access_error_is_raised_dan2x" |
        "records_join_keeps_record_in_place_dan2x" |
        "records_join_with_sync_warning_keeps_record_in_place_dan2x" |
        "records_missing_record_reads_default_dan2x" |
        "records_torn_record_is_skipped_dan2x" |
        "records_torn_single_read_is_raised_dan2x" |
        "records_write_is_atomic_dan2x" |
        "retire_access_error_with_open_record_is_raised_dan1x" |
        "retire_access_error_with_open_record_is_raised_dan2x" |
        "retire_access_error_without_record_is_raised_dan1x" |
        "retire_access_error_without_record_is_raised_dan2x" |
        "retire_close_records_time_and_actor_dan2x" |
        "retire_close_with_kept_folder_still_closes_dan2x" |
        "retire_failed_transition_keeps_prior_bytes_dan2x" |
        "retire_second_close_keeps_saved_record_dan1x" |
        "retire_second_close_keeps_saved_record_dan2x")
}
