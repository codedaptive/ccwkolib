# Test provenance

The lifecycle, scope and promotion tests listed here are ports or adaptations of the cited Dan and Wuji cases unless marked spec-written; tests not listed are written from the spec.

| Test | Location | Source repository | Commit | Source path | Note |
| --- | --- | --- | --- | --- | --- |
| `second_join_is_refused` | `src/lifecycle/apply_tests.rs` | Dan 1.x; Dan 2.x | `91d8e7e9b`; `70f2c0d94` | `lib/dan/patrol/work_order_records.py` | |
| `join_keeps_record_in_place` | `src/lifecycle/apply_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_remove_joined.py::test_join_keeps_folder` | |
| `close_requires_push_read_back` | `src/lifecycle/apply_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_zone_push.py::test_land_zone` | |
| `close_with_kept_folder_still_closes` | `src/lifecycle/apply_tests.rs` | Dan 1.x | `91d8e7e9b` | `retirement.py::_retire` | Kept-folder branch. |
| `second_close_keeps_saved_record` | `src/lifecycle/apply_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_retire_request.py::test_second_retire_keeps_existing_record_and_input` | The repeat close succeeds with the order unchanged (SPEC section 4 rule 1). |
| `end_set_is_repeatable` | `src/dark/ledger_set_end_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_end_set.py::test_end_reports_each_release_and_is_repeatable` | Ended sets are kept; the second end changes nothing (SPEC section 8 rule 3). |
| `end_absent_set_creates_nothing` | `src/dark/ledger_set_end_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_end_set.py::test_end_without_set_file_does_not_create_one` | Absent means never named: not found, not "already ended". |
| `replacement_set_kept` | `src/dark/ledger_set_name_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_end_set.py::test_end_keeps_replacement_with_same_name` | |
| `join_refuses_ended_set` | `src/sets/check_join_set_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_ccwuji_join.py::test_join_lock_order` | Ended row, as `set-ended`. |
| `join_refuses_changed_members` | `src/sets/check_join_set_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_ccwuji_join.py::test_join_lock_order` | Changed-members row, as `set-mismatch`. |
| `join_refuses_renamed_set` | `src/sets/check_join_set_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_ccwuji_join.py::test_join_lock_order` | Renamed row, as `set-mismatch`. |
| `join_preserves_resolved_partner_order` | `src/dark/ledger_apply_tests.rs` | Dan 2.x | `70f2c0d94` | `test_land_folders_ccwuji_join.py::test_join_lock_order` | Member and partner order row (SPEC section 7 rule 2). |
| `cut_refuses_missing_goal_or_done` | `src/lifecycle/cut_tests.rs` | Dan 2.x | `70f2c0d94` | `test_landing_request_guards.py::test_missing_metadata_precedes_folder_creation` | |
| `recut_cannot_replace_record` | `src/lifecycle/cut_tests.rs` | Dan 2.x | `70f2c0d94` | `test_landing_request_guards.py::test_recut_cannot_replace_or_move_a_folder` | |
| `recut_reads_predecessor_partners` | `src/lifecycle/cut_tests.rs` | Dan 2.x | `70f2c0d94` | `membership.py:150-162` | `_cut_partners`: predecessor found by `attempt_of`, not work-order name reuse. |
| `failed_clean_still_closes_with_evidence` | `src/lifecycle/apply_tests.rs` | Spec-written | | SPEC §4 rule 2 (designer ruling #198) | Spec-written; Dan 2.x `clean_failure_leaves_order_open_dan2x` deliberately not carried over. |
| `clean_path_as_is` | `src/scope/clean_path_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/need_path.rs` | |
| `trailing_slash_removed` | `src/scope/clean_path_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/need_path.rs` | |
| `line_break_refused` | `src/scope/clean_path_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/need_path.rs` | |
| `parent_component_refused` | `src/scope/clean_path_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/need_path.rs` | |
| `dot_name_kept` | `src/scope/clean_path_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/need_path.rs` | |
| `whole_tree_refused` | `src/scope/need_path_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/need_path.rs` | |
| `dedupe_keeps_first_and_order` | `src/scope/check_paths_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/check_need_paths.rs` | |
| `empty_call_refused` | `src/scope/check_paths_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/check_need_paths.rs` | |
| `every_refusal_reported` | `src/scope/check_paths_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/check_need_paths.rs` | |
| `gaps_exclude_declared` | `src/scope/gaps_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/gaps_tests.rs::only_the_needed_paths_outside_the_work_order_are_gaps` | |
| `gaps_keep_need_order` | `src/scope/gaps_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/gaps_tests.rs::gaps_keep_needed_paths_order` | |
| `gaps_list_repeat_need_once` | `src/scope/gaps_tests.rs` | Wuji | `f881eadc5` | `crates/wuji-types/src/folders/gaps.rs` | Each path appears once at its first need (SPEC §6 rule 4). |
| `need_on_declared_path_is_kept` | `src/scope/add_needs_tests.rs` | Wuji | `f881eadc5` | `crates/folders/src/need/add_needed_tests.rs::a_work_order_path_not_yet_needed_is_still_added` | |
| `repeat_need_is_appended` | `src/scope/add_needs_tests.rs` | Wuji | `f881eadc5` | `crates/folders/src/need/add_needed_tests.rs::a_path_already_needed_answers_none` | Wuji returns None; we append (SPEC §6 rule 3). |
| `need_line_round_trip` | `tests/need_line_round_trip.rs` | Wuji | `f881eadc5` | `crates/folders/src/need/encode_need_line.rs` | |
| `torn_need_line_counted` | `src/scope/parse_need_log_tests.rs` | Wuji | `f881eadc5` | `crates/folders/src/need/parse_need_log.rs` | |
| `policy_items_refused` | `src/promotion/decode_policy_tests.rs` | Wuji | `b84b9e75b`; `01f8fbd52^` | `crates/wuji-types/src/land/evidence/item_alternatives_tests.rs::item_alternatives_splits_each_item`; `crates/land/src/evidence/item_alternatives.rs` | Wuji drops empty alternatives (`a\|` reads as `a`); we refuse them as `bad-policy` (SPEC §9b Policy). |
| `item_takes_first_status_of_its_alternatives` | `src/promotion/evaluate_tests.rs` | Wuji | `b84b9e75b` | `crates/wuji-types/src/land/evidence/missing_items_tests.rs::missing_items_lists_each_item_no_readable_name_holds` | Any one alternative holds the item. Wuji answers held or missing only; we also tell failed, held and stale apart (SPEC §9b rule 5). |
| `unmet_items_listed_in_policy_order` | `src/promotion/evaluate_tests.rs` | Wuji | `b84b9e75b`; `01f8fbd52^` | `crates/land/src/evidence/missing_names_tests.rs::missing_names_lists_each_rule_item_no_readable_record_holds`; `crates/land/src/evidence/missing_names.rs` | Rule order kept. Wuji lists every unmet item as missing; we list it under its own status (SPEC §9b rule 5). |
| `empty_list_is_eligible` | `src/promotion/evaluate_tests.rs` | Wuji | `b84b9e75b` | `crates/land/src/evidence/missing_names_tests.rs::missing_names_lists_each_rule_item_no_readable_record_holds` | The "an empty rule" row. |
