# ccwkolib fixtures

## What these are

Language-neutral input and expected cases for the ccwkolib library. Each file holds one JSON object at `cases/<area>/<name>.json`.

| Field | Meaning |
|---|---|
| `name` | Same as the file name |
| `area` | Same as the folder name |
| `input` | An `operation` and its arguments |
| `expected` | The result, refusal or end state |
| `provenance` | `repo`, `commit`, `path`, `test`, `line`, with optional `note`, `also`, `spec` |
| `disagreement` | Optional: id of a Dan 1.x against Dan 2.x difference |
| `pre_change` | Optional: the behaviour is about to change |
| `owner` | Optional: the behaviour belongs to another tool (`wuji`); a ccwkolib suite skips these fixtures |

The work-order conventions are the reference for the layout.

## Field mapping

Source names map to these spec keys in the fixtures.

| Source | In fixtures |
|---|---|
| `zone` | `group` |
| `request`, `wo` | `work_order` |
| `tip` | `observed_revision` |
| epoch time | ISO time |
| `open_records` | `list` operation (spec section 9a) |

In set records, `partners` holds group names only: the spec partner reduced to its group. In scope gaps, `needed_paths` stands for the paths of the spec's `needs` entries (spec section 3); the source tests carry no time or actor for them. Need lines and need entries carry only `time`, `path` and `actor` (spec section 6 rule 3); the source's `zone`, `request` and `gap` are dropped from them.

`need_already_recorded_adds_nothing` retains its source expectation, but the library test expects the existing need plus the repeated entry: spec section 6 rule 3 makes needs append-only. `need_call_names_first_refused_path` retains the source's first-refusal expectation; the library test checks both refused paths, as required by section 6 rule 2.

The six `cut_refuses_goal_*` and `cut_refuses_done_when_*` fixtures check `missing-goal-or-done` and no returned record; their Dan exit codes, command wording and folder creation are outside the library.

## Sources

| Source | Commit |
|---|---|
| Dan 1.x | `91d8e7e9bc0cec4151fe0676a4356ac53277c7eb` |
| Dan 2.x | `70f2c0d9435347aae984f83eec811cb3346ec3f0` |
| Wuji | `f881eadc5` and `d0152587d` (short ids: the full commits are not in the source material) |

Times are ISO 8601 UTC text. Wuji epoch values are converted, with the originals in each note. Revisions are opaque text.

## Fixtures

There are 163 fixtures.

Source paths are relative to the repository named in each fixture's provenance.

### Scope gaps (Wuji)

Count: 43.

| Fixture | Shows | Source |
|---|---|---|
| `blank_need_lines_skipped` | blank log lines ignored | `crates/folders/src/need/parse_need_log_tests.rs:35` |
| `clean_path_as_is` | clean path unchanged | `crates/wuji-types/src/folders/need_path_tests.rs:6` |
| `clean_paths_keep_given_order` | order kept | `crates/wuji-types/src/folders/check_need_paths_tests.rs:8` |
| `dedupe_keeps_first_and_order` | duplicates dropped | `crates/wuji-types/src/folders/check_need_paths_tests.rs:13` |
| `dot_name_kept` | dot-named folder allowed | `crates/wuji-types/src/folders/need_path_tests.rs:38` |
| `empty_call_refused` | no paths refused | `crates/folders/src/need/need_paths_tests.rs:13` |
| `empty_need_log_reads_empty` | empty log | `crates/folders/src/need/parse_need_log_tests.rs:34` |
| `every_refusal_reported` | all bad paths listed | `crates/wuji-types/src/folders/check_need_paths_tests.rs:15` |
| `first_need_added_to_empty_list` | first need added | `crates/folders/src/need/add_needed_tests.rs:32` |
| `gaps_empty_when_declared_covers_needs` | no gaps when declared | `crates/wuji-types/src/folders/gaps_tests.rs:26` |
| `gaps_empty_when_nothing_needed` | no gaps without needs | `crates/wuji-types/src/folders/gaps_tests.rs:21` |
| `gaps_exclude_declared` | declared paths excluded | `crates/wuji-types/src/folders/gaps_tests.rs:32` |
| `gaps_keep_need_order` | gaps in need order | `crates/wuji-types/src/folders/gaps_tests.rs:38` |
| `garbage_need_line_counted` | garbage line counted | `crates/folders/src/need/parse_need_log_tests.rs:14` |
| `line_break_refused` | line break in path | `crates/wuji-types/src/folders/need_path_tests.rs:16` |
| `need_already_recorded_adds_nothing` | repeat need ignored | `crates/folders/src/need/add_needed_tests.rs` `a_path_already_needed_answers_none` |
| `need_call_dedupes_after_cleaning` | duplicates after cleaning | `crates/folders/src/need/need_paths_tests.rs:12` |
| `need_call_names_first_refused_path` | first bad path named | `crates/folders/src/need/need_paths_tests.rs:15` |
| `need_call_with_refused_path_is_refused` | one bad path refuses call | `crates/folders/src/need/need_paths_tests.rs:14` |
| `need_entry_on_declared_path` | entry for declared path | `crates/folders/src/need/need_record_for_tests.rs:7` |
| `need_entry_outside_declared_paths` | entry for new path | `crates/folders/src/need/need_record_for_tests.rs:7` |
| `need_leaves_other_fields_unchanged` | other fields kept | `crates/folders/src/need/add_needed_tests.rs:50` |
| `need_line_actor_wrong_type_counted` | bad actor type | `crates/folders/src/need/parse_need_log_tests.rs:27` |
| `need_line_escapes_quote_and_line_break` | escaping round trip | `crates/folders/src/need/encode_need_line_tests.rs:11` |
| `need_line_extra_key_counted` | extra key | `crates/folders/src/need/parse_need_log_tests.rs:20` |
| `need_line_missing_key_counted` | missing key | `crates/folders/src/need/parse_need_log_tests.rs:19` |
| `need_line_not_an_object_counted` | line not an object | `crates/folders/src/need/parse_need_log_tests.rs:23` |
| `need_line_path_wrong_type_counted` | bad path type | `crates/folders/src/need/parse_need_log_tests.rs:26` |
| `need_line_repeated_key_counted` | repeated key | `crates/folders/src/need/parse_need_log_tests.rs:21` |
| `need_line_repeated_key_hiding_missing_counted` | repeat hides a missing key | `crates/folders/src/need/parse_need_log_tests.rs:22` |
| `need_line_round_trip` | encode then parse | `crates/folders/src/need/encode_need_line_tests.rs:9` |
| `need_line_time_wrong_type_counted` | bad time type | `crates/folders/src/need/parse_need_log_tests.rs:18` |
| `need_log_without_final_line_break` | last line unterminated | `crates/folders/src/need/parse_need_log_tests.rs:36` |
| `need_on_declared_path_is_kept` | declared path still recorded | `crates/folders/src/need/add_needed_tests.rs:43` |
| `parent_component_refused` | parent component in path | `crates/wuji-types/src/folders/need_path_tests.rs:23` |
| `repeated_refused_path_reported_once` | bad path listed once | `crates/wuji-types/src/folders/check_need_paths_tests.rs:14` |
| `torn_last_need_line_counted` | torn last line | `crates/folders/src/need/parse_need_log_tests.rs:37` |
| `torn_need_line_counted` | torn middle line | `crates/folders/src/need/parse_need_log_tests.rs:15` |
| `trailing_slash_removed` | trailing slash removed | `crates/wuji-types/src/folders/need_path_tests.rs:11` |
| `whole_tree_refusal_names_given_path` | refusal names given text | `crates/wuji-types/src/folders/check_need_paths_tests.rs:10` |
| `whole_tree_refused` | whole tree refused | `crates/wuji-types/src/folders/need_path_tests.rs:29` |
| `whole_tree_with_slash_refused` | whole tree, one slash | `crates/wuji-types/src/folders/need_path_tests.rs:29` |
| `whole_tree_with_two_slashes_refused` | whole tree, two slashes | `crates/wuji-types/src/folders/need_path_tests.rs:29` |

### Partners (Wuji, two from Dan 2.x)

Count: 19.

| Fixture | Shows | Source |
|---|---|---|
| `base_without_partners_kept` | base with no partners | `crates/verbs/src/request_base/recorded_base_of_tests.rs:15` |
| `bases_on_other_kind_not_recorded` | non-join outcome ignored | `crates/wuji-types/src/join/recorded_base_tests.rs:78` |
| `bases_read_after_unrelated_values` | unrelated values skipped | `crates/wuji-types/src/join/recorded_base_tests.rs:61` |
| `both_bases_unreadable_reports_before` | before error reported first | `crates/wuji-types/src/join/recorded_base_tests.rs:85` |
| `failed_join_bases_recorded` | failed join keeps bases | `crates/wuji-types/src/join/recorded_base_tests.rs:59` |
| `first_of_repeated_bases_taken` | first repeat wins | `crates/wuji-types/src/join/recorded_base_tests.rs:66` |
| `intended_join_bases_recorded` | intended join keeps bases | `crates/wuji-types/src/join/recorded_base_tests.rs:58` |
| `join_outcome_bases_recorded` | done join keeps bases | `crates/wuji-types/src/join/recorded_base_tests.rs:56` |
| `join_with_only_unrelated_values_not_recorded` | no base values | `crates/wuji-types/src/join/recorded_base_tests.rs:72` |
| `join_without_values_not_recorded` | no values at all | `crates/wuji-types/src/join/recorded_base_tests.rs:70` |
| `observed_revision_is_opaque_text` | revision not interpreted | `crates/wuji-types/src/folders/request_partner.rs:7` |
| `only_base_after_not_recorded` | before missing | `crates/wuji-types/src/join/recorded_base_tests.rs:77` |
| `only_base_before_not_recorded` | after missing | `crates/wuji-types/src/join/recorded_base_tests.rs:76` |
| `partner_merge_is_base_and_boundary_dan2x` | partner merge becomes base | `tests/unit/test_land_folders_wo_cut_folder.py:146` |
| `partner_order_kept` | partner order kept | `crates/verbs/src/request_base/recorded_base_of_tests.rs:20` |
| `partner_order_kept_dan2x` | set member order kept | `tests/unit/test_landing_publish_moves.py:140` |
| `partner_work_order_is_carried` | partner work order kept | `crates/verbs/src/request_base/recorded_base_of_tests.rs:37` |
| `torn_base_before_unreadable` | torn base text | `crates/wuji-types/src/join/recorded_base_tests.rs:80` |
| `wrong_shape_base_after_unreadable` | wrong base shape | `crates/wuji-types/src/join/recorded_base_tests.rs:90` |

### Interrupted recovery (Wuji)

Count: 3.

Expected values come from the struct at `crates/wuji-types/src/recover_stopped.rs:4-7` and the two tests that exist. No test asserts that completed records survive.

| Fixture | Shows | Source |
|---|---|---|
| `stopped_batch_cause_is_reachable` | cause of a stopped batch | `crates/wuji-types/src/recover_stopped_source_tests.rs:18` |
| `stopped_batch_message_is_error_message` | message is the error's | `crates/wuji-types/src/recover_stopped_display_tests.rs:22` |
| `stopped_batch_returns_completed` | completed records returned | `crates/wuji-types/src/recover_stopped.rs:4` |

### Known failures (Dan 2.x)

Count: 3.

Expected values come from the draft spec (section 4 rule 1, section 4 rule 2, section 7), backed by the nearest source test.

| Fixture | Shows | Source |
|---|---|---|
| `delayed_removal_close_with_kept_folder` | close does not wait for removal | `tests/unit/test_land_folders_zone_push.py:141` |
| `omitted_partner_revision_read_back` | partner revision read back | `tests/unit/test_landing_cut_partners.py:43` |
| `repeated_join_refused` | second join refused | `tests/unit/test_land_folders_ccwuji_join.py:150` |

### Work orders (Dan 1.x and 2.x)

Count: 95.

| Fixture | Shows | Source |
|---|---|---|
| `clean_absent_keeps_folder_dan2x` | absent clean keeps folder | `tests/unit/test_land_folders_completion_clean.py:80` |
| `clean_failed_keeps_folder_dan2x` | failed clean keeps folder | `tests/unit/test_land_folders_completion_clean.py:79` |
| `clean_failure_leaves_order_open_dan2x` | failed clean leaves order open | `tests/unit/test_land_folders_completion_clean.py:137` |
| `clean_join_leaves_build_output_dan2x` | join does not clean | `tests/unit/test_land_folders_remove_joined.py:78` |
| `clean_join_removes_folder_and_closes_dan1x` | join removes and closes | `zone/tests/integration/test_land_folders_remove_joined.py:87` |
| `clean_not_started_keeps_folder_dan2x` | unstarted clean keeps folder | `tests/unit/test_land_folders_completion_clean.py:82` |
| `clean_refused_keeps_folder_dan2x` | refused clean keeps folder | `tests/unit/test_land_folders_completion_clean.py:84` |
| `clean_refused_removal_at_join_stays_open_dan1x` | refused removal stays open | `zone/tests/integration/test_land_folders_remove_joined.py:91` |
| `clean_result_saved_in_closed_record_dan2x` | clean result saved, closed record | `tests/unit/test_land_folders_completion_clean.py:73` |
| `clean_result_saved_in_open_record_dan2x` | clean result saved, open record | `tests/unit/test_land_folders_completion_clean.py:73` |
| `clean_success_closes_order_dan2x` | successful clean closes order | `tests/unit/test_land_folders_completion_clean.py:137` |
| `cut_failed_first_cut_leaves_no_record_dan2x` | failed cut, no record | `tests/unit/test_land_folders_wo_cut_folder.py:60` |
| `cut_failed_first_cut_record_already_gone_dan2x` | failed cut, record already gone | `tests/unit/test_land_folders_wo_cut_folder.py:60` |
| `cut_failed_transition_keeps_prior_bytes_dan2x` | failed cut keeps stored bytes | `tests/unit/test_land_folders_wo_cut_folder.py:113` |
| `cut_interrupted_after_folder_keeps_record_dan2x` | interrupted cut keeps record | `tests/unit/test_land_folders_wo_cut_folder.py:134` |
| `cut_partner_conflict_leaves_no_record_dan2x` | partner conflict refused | `tests/unit/test_landing_request_guards.py:184` |
| `cut_record_fields_dan1x` | record written by cut | `zone/tests/integration/test_land_folders_wo_cut_folder.py:134` |
| `cut_record_fields_dan2x` | record written by cut | `tests/unit/test_land_folders_wo_cut_folder.py:125` |
| `cut_recut_cannot_move_group_folder_gone_dan2x` | recut to another group, folder gone | `tests/unit/test_landing_request_guards.py:133` |
| `cut_recut_cannot_move_group_folder_present_dan2x` | recut to another group, folder present | `tests/unit/test_landing_request_guards.py:133` |
| `cut_recut_cannot_replace_record_folder_present_dan2x` | recut cannot replace, folder present | `tests/unit/test_landing_request_guards.py:133` |
| `cut_recut_keeps_closed_prior_goal_and_done_dan2x` | recut of closed order keeps goal and done | `tests/unit/test_landing_request_guards.py:120` |
| `cut_recut_keeps_open_prior_goal_and_done_dan2x` | recut of open order keeps goal and done | `tests/unit/test_landing_request_guards.py:120` |
| `cut_recut_refuses_partial_prior_dan2x` | partial recut refused | `tests/unit/test_landing_request_guards.py:117` |
| `cut_refuses_done_when_absent_dan2x` | done condition absent | `tests/unit/test_landing_request_guards.py:37` |
| `cut_refuses_done_when_blank_dan2x` | done condition blank | `tests/unit/test_landing_request_guards.py:37` |
| `cut_refuses_done_when_empty_dan2x` | done condition empty | `tests/unit/test_landing_request_guards.py:37` |
| `cut_refuses_goal_absent_dan2x` | goal absent | `tests/unit/test_landing_request_guards.py:37` |
| `cut_refuses_goal_blank_dan2x` | goal blank | `tests/unit/test_landing_request_guards.py:37` |
| `cut_refuses_goal_empty_dan2x` | goal empty | `tests/unit/test_landing_request_guards.py:37` |
| `join_explicit_non_join_dan1x` | not-joined outcome refused | `zone/tests/integration/test_land_folders_ccwuji_join.py:166` |
| `join_kept_folder_with_sync_warning_dan1x` | kept folder and warning | `zone/tests/integration/test_land_folders_remove_joined.py:34` |
| `join_preserves_resolved_partner_order_dan2x` | partner order kept | `tests/unit/test_land_folders_ccwuji_join.py:29` |
| `join_refuses_changed_members_dan2x` | changed set members refused | `tests/unit/test_land_folders_ccwuji_join.py:31` |
| `join_refuses_ended_set_dan2x` | ended set refused | `tests/unit/test_land_folders_ccwuji_join.py:32` |
| `join_refuses_renamed_set_dan2x` | renamed set refused | `tests/unit/test_land_folders_ccwuji_join.py:33` |
| `membership_missing_partner_warns_before_cut_dan2x` | warning before creation | `tests/unit/test_landing_cut_partners.py:66` |
| `membership_missing_partner_warns_once_dan2x` | one warning per partner | `tests/unit/test_landing_cut_partners.py:43` |
| `membership_named_unjoined_foreign_published_silent_dan2x` | cases with no warning | `tests/unit/test_landing_cut_partners.py:55` |
| `membership_recut_reads_predecessor_partners_dan2x` | predecessor partners read | `tests/unit/test_landing_cut_partners.py:43` |
| `membership_retired_partner_warning_dan2x` | retired partner still warns | `tests/unit/test_landing_cut_partners.py:43` |
| `membership_torn_record_does_not_hide_warning_dan2x` | torn record does not hide warning | `tests/unit/test_landing_cut_partners.py:86` |
| `open_list_excludes_closed_dan2x` | closed orders not listed | `tests/unit/test_landing_review_boundaries.py:54` |
| `partners_available_request_identity_dan2x` | partner keeps work order | `lib/dan/landing/folders/sets.py:51` |
| `partners_missing_request_uses_group_dan2x` | partner falls back to group | `lib/dan/landing/folders/sets.py:52` |
| `records_access_error_is_raised_dan2x` | access error raised | `tests/unit/test_landing_interrupted_work.py:104` |
| `records_join_keeps_record_in_place_dan2x` | joined record stays open | `tests/unit/test_land_folders_remove_joined.py:83` |
| `records_join_with_sync_warning_keeps_record_in_place_dan2x` | joined record stays open despite sync warning | `tests/unit/test_land_folders_remove_joined.py:83` |
| `records_missing_record_reads_default_dan2x` | default only when absent | `tests/unit/test_landing_interrupted_work.py:98` |
| `records_moved_group_leaves_order_unjoined_dan2x` | moved group, not joined | `tests/unit/test_land_folders_remove_joined.py:86` |
| `records_present_record_ignores_default_dan2x` | present record wins over default | `tests/unit/test_landing_interrupted_work.py:100` |
| `records_show_unknown_id_refused_dan2x` | unknown id refused | `tests/program/test_land_folders.py:82` |
| `records_torn_record_is_skipped_dan2x` | list skips torn record | `tests/unit/test_landing_review_boundaries.py:54` |
| `records_torn_single_read_is_raised_dan2x` | single torn read raises | `tests/unit/test_landing_interrupted_work.py:102` |
| `records_write_is_atomic_dan2x` | whole durable write | `tests/unit/test_landing_interrupted_work.py:42` |
| `records_write_is_atomic_two_writers_dan2x` | two writers, whole reads | `tests/unit/test_landing_interrupted_work.py:91` |
| `remove_after_close_keeps_original_time_and_reason_dan2x` | close time and reason kept | `tests/unit/test_landing_folder_removal.py:84` |
| `remove_dropped_folder_closes_record_dan2x` | drop with reason closes record | `tests/unit/test_landing_folder_removal.py:85` |
| `remove_dropped_unique_work_preserved_before_close_dan2x` | drop preserves unique work first | `tests/unit/test_landing_folder_removal.py:237` |
| `remove_failed_preservation_keeps_order_open_dan2x` | failed preservation stays open | `tests/unit/test_landing_folder_removal.py:248` |
| `remove_failed_removal_keeps_record_dan2x` | failed removal keeps record | `tests/unit/test_land_folders_folder_remove.py:39` |
| `remove_forced_unique_work_preserved_before_close_dan2x` | force preserves unique work first | `tests/unit/test_landing_folder_removal.py:237` |
| `remove_joined_without_remote_reaches_removal_dan1x` | no remote, removal attempted | `zone/tests/integration/test_land_folders_folder_remove.py:43` |
| `remove_joined_without_remote_refused_dan2x` | no remote, refused | `tests/unit/test_landing_folder_removal.py:252` |
| `remove_missing_folder_forced_closes_record_dan2x` | forced removal of missing folder closes | `tests/unit/test_landing_folder_removal.py:82` |
| `remove_no_own_work_needs_no_preservation_dan2x` | no own work to preserve | `tests/unit/test_landing_folder_removal.py:254` |
| `remove_present_folder_closes_record_dan2x` | removal closes record | `tests/unit/test_landing_folder_removal.py:82` |
| `remove_refused_drop_of_missing_folder_dan2x` | drop of missing folder refused | `tests/unit/test_landing_folder_removal.py:61` |
| `remove_refused_drop_without_reason_dan2x` | drop without reason refused | `tests/unit/test_landing_folder_removal.py:61` |
| `remove_refused_folder_missing_dan2x` | missing folder refused | `tests/unit/test_landing_folder_removal.py:61` |
| `remove_refused_record_without_folder_dan2x` | record without folder refused | `tests/unit/test_landing_folder_removal.py:61` |
| `remove_refused_unsaved_changes_dan2x` | unsaved changes refused | `tests/unit/test_landing_folder_removal.py:61` |
| `remove_unique_work_preserved_before_close_dan2x` | unique work preserved first | `tests/unit/test_landing_folder_removal.py:237` |
| `remove_unique_work_without_remote_keeps_order_open_dan2x` | unique work, no remote, stays open | `tests/unit/test_landing_folder_removal.py:250` |
| `remove_work_already_remote_needs_no_preservation_dan2x` | work already remote | `tests/unit/test_landing_folder_removal.py:254` |
| `retire_access_error_with_open_record_is_raised_dan1x` | access error raised, open record | `zone/tests/integration/test_land_folders_retire_request.py:57` |
| `retire_access_error_with_open_record_is_raised_dan2x` | access error raised, open record | `tests/unit/test_land_folders_retire_request.py:57` |
| `retire_access_error_without_record_is_raised_dan1x` | access error raised, no record | `zone/tests/integration/test_land_folders_retire_request.py:62` |
| `retire_access_error_without_record_is_raised_dan2x` | access error raised, no record | `tests/unit/test_land_folders_retire_request.py:62` |
| `retire_close_records_time_and_actor_dan2x` | close time and actor | `tests/unit/test_landing_interrupted_work.py:69` |
| `retire_close_with_kept_folder_still_closes_dan2x` | kept folder still closes | `lib/dan/landing/folders/retirement.py:107` (source; no test reaches it) |
| `retire_failed_transition_keeps_prior_bytes_dan2x` | failed save changes nothing | `tests/unit/test_landing_interrupted_work.py:64` |
| `retire_open_record_replaces_earlier_closed_dan1x` | new closed record replaces old | `zone/tests/integration/test_land_folders_retire_request.py:71` |
| `retire_open_record_replaces_earlier_closed_dan2x` | new closed record replaces old | `tests/unit/test_land_folders_retire_request.py:71` |
| `retire_open_record_vanishes_after_save_dan1x` | vanished open record tolerated | `zone/tests/integration/test_land_folders_retire_request.py:50` |
| `retire_open_record_vanishes_after_save_dan2x` | vanished open record tolerated | `tests/unit/test_land_folders_retire_request.py:50` |
| `retire_second_close_keeps_saved_record_dan1x` | second close changes nothing | `zone/tests/integration/test_land_folders_retire_request.py:33` |
| `retire_second_close_keeps_saved_record_dan2x` | second close changes nothing | `tests/unit/test_land_folders_retire_request.py:33` |
| `sets_end_absent_set_creates_nothing_dan2x` | ending an absent set | `tests/unit/test_land_folders_end_set.py:53` |
| `sets_end_during_release_dan1x` | end during release | `zone/tests/integration/test_land_folders_end_set.py:45` |
| `sets_end_during_release_dan2x` | end during release | `tests/unit/test_land_folders_end_set.py:37` |
| `sets_end_refuses_members_dan2x` | members refused | `tests/unit/test_land_folders_end_set.py:57` |
| `sets_end_set_is_repeatable_dan1x` | set end twice | `zone/tests/integration/test_land_folders_end_set.py:43` |
| `sets_end_set_is_repeatable_dan2x` | set end twice | `tests/unit/test_land_folders_end_set.py:35` |
| `sets_replacement_set_kept_dan2x` | replacement set kept | `tests/unit/test_land_folders_end_set.py:67` |

## Disagreements between Dan 1.x and Dan 2.x

| Id | 1.x fixtures | 2.x fixtures | Why a side is missing or limited |
|---|---|---|---|
| `record_store_v55_and_notify` | `cut_record_fields_dan1x` | `cut_record_fields_dan2x` | Covers the v55 flag only; no test asserts the notify default sender. |
| `cleanup_vs_completion_clean` | `clean_join_removes_folder_and_closes_dan1x` | `clean_join_leaves_build_output_dan2x` | Completion clean exists only in 2.x; the 1.x joined-folder finishing step does a different job. |
| `folder_remove_backup` | `remove_joined_without_remote_reaches_removal_dan1x` | `remove_joined_without_remote_refused_dan2x` | Not a clean pair: see Notes. |
| `set_end_release` | `sets_end_set_is_repeatable_dan1x` | `sets_end_set_is_repeatable_dan2x` | Both sides present. |
| `partner_side` | none | `partners_available_request_identity_dan2x`, `partners_missing_request_uses_group_dan2x` | 1.x uses ancestry. |
| `warn_missing_partners` | none | `membership_missing_partner_warns_once_dan2x` | No 1.x test asserts the advice, and a module it needs is absent. |
| `zone_set_keys` | none | none | Neither side has a qualifying pair: both implementations return the supplied record extended with name and partners, and the 2.x assertion supplies no named or squashed key. |
| `cut_time_set_partners` | none | none | Neither snapshot asserts the differing partner selection. |
| `join_time_set_partners` | none | none | Both lock-order tests replace the selection with identity and assert forwarding order only. |
| `cut_partners_refusals` | none | none | 1.x needs absent request-validation modules; 2.x own-work detection depends on history. A mocked conflict is covered by `cut_partner_conflict_leaves_no_record_dan2x`. |
| `request_partners` | none | none | No direct assertion; 1.x lacks the modules involved. |

## Fixtures whose source side the spec rejects

`tests/fixtures_drive.rs` (`skipped_side_rejected_by_spec`) does not run these, because the spec rules against the behaviour they record. They stay as source evidence.

| Fixture | Rejected by |
|---|---|
| `clean_failure_leaves_order_open_dan2x` | spec section 4 rule 2: a failed clean still closes the order |
| `cut_recut_keeps_closed_prior_goal_and_done_dan2x` | spec section 4 rule 5: a recut is a new work order; ids are never reused |
| `cut_recut_keeps_open_prior_goal_and_done_dan2x` | spec section 4 rule 5: a recut is a new work order; ids are never reused |
| `sets_end_during_release_dan2x` | spec section 8 rule 2: a manual end releases only the members still open |
| `sets_end_set_is_repeatable_dan2x` | spec section 8 rule 2: a manual end releases only the members still open |

## Pre-change fixtures

These 1.x fixtures are marked `pre_change`:

- `clean_join_removes_folder_and_closes_dan1x`
- `clean_refused_removal_at_join_stays_open_dan1x`
- `join_kept_folder_with_sync_warning_dan1x`
- `remove_joined_without_remote_reaches_removal_dan1x`
- `sets_end_during_release_dan1x`
- `sets_end_set_is_repeatable_dan1x`

All of this behaviour is about to change. Set end at publication and manual set end (the two 1.x `sets_end_` fixtures) belong to spec section 8 rule 2. Join exit 6 and manual folder remove (the other four) belong to spec section 4 rule 2 (close follows push_verified at once; a kept folder still closes) and section 5 rule 3.

The 2.x `sets_end_set_is_repeatable_dan2x` and `sets_end_during_release_dan2x` also show a manual set end releasing every member at once, which spec section 8 rule 2 replaces. They are not marked `pre_change`, because that mark covers only the 1.x behaviour named as about to change. They are listed under "Fixtures whose source side the spec rejects".

## Source behaviour with no fixture

### Scope gaps

- Sorted insertion of needs: spec section 6 keeps need order.
- Accepting an empty list: conflicts with spec section 6 rule 2; `empty_call_refused` covers the rule.
- Further single-path repeats of the need-path rules: already shown.
- Gap type in the need log: the stored gap key is dropped (spec section 3, section 6 rule 4).
- Zone type and request type in the need log (`parse_need_log_tests.rs:25` and `:24`): a need line has no such keys (spec section 6 rule 3); a line that carries one has an extra key, which `need_line_extra_key_counted` covers.
- Need entry and need line with no request (`need_record_for_tests.rs:7`, third row, and `encode_need_line_tests.rs:10`): an entry does not carry the work order, so they repeat `need_entry_outside_declared_paths` and `need_line_round_trip`.
- Negative time: no equivalent in ISO text.
- Kind and base unchanged after a need: both fields are dropped by spec section 3.

### Partners

- Wuji `crates/join/tests/partner_base` is all Git-backed (real repositories, ancestry, replay).

### Work orders: records and folders

- Notify default sender; access error while listing open records: no test.
- 1.x task cut, zone cut, open-record listing and record read: no 1.x test; 2.x fixtures cover the rules.
- 1.x exact-identity, owned-folder, detached and missing-folder removal tests: Git-backed or need absent modules.
- 1.x cut Git work, stale branch clearing and warm clone: Git and filesystem, no test.
- 2.x root links: symlinks and path expansion.
- 2.x sparse request and status, containment, forced save, harness file discard and join protection of sparse changes: Git or working-tree files.
- 2.x queued-order removal refusal: the removal code has no queue check.
- 2.x findings holding and claiming: Dan findings policy.
- 2.x request metadata passing and disabled folder commands: command wiring and configuration.
- 2.x fold and ended sweep: Dan policy.
- Record tests for publish evidence and notices (both versions): outside this work.
- 2.x completion-clean rows for zone clean and a missing zone make file: they repeat the pass and absent rules through Dan's tool checkout.
- 2.x folder-remove drop rows: same outcome as plain removal; the drop reason is covered by `remove_dropped_folder_closes_record_dan2x`.
- 2.x force and drop modes of the refused, unset, contained and no-unique-unset rows: same assertions as plain mode.
- Other review boundary tests: review, validation and process checks.

### Work orders: sets, membership, join and partners

- Minimum-member, distinct-group and exclusive-group naming rules: no asserting test.
- `list` fields beyond the ids (state, partners, last outcomes and gaps, spec section 9a): the source asserts only which ids are listed (`open_list_excludes_closed_dan2x`, `records_torn_record_is_skipped_dan2x`), so these fields have no fixture.
- Release at close, end at last close, released stays released: the `sets_end_set_is_repeatable_` fixtures on both sides assert that a manual set end releases every member at once, which spec section 8 rule 2 replaces (release at each member's close; the set ends at its last close). Per-close release itself is not asserted by the snapshots.
- 1.x release on publication, status fallback, retry and leftover folders: the code is absent.
- Refusing release with an active lead: process and filesystem.
- Partner ancestry, reachability, own-work checks, rejoin boundaries, conflicts, replay and ref movement: Wuji's (spec section 7 rule 1).
- Lock acquisition, sparse paths, proof selection and carrying checks: execution or testing policy.
- Failed-batch grouping, approvals, held changes, notices and re-staging: Dan scheduling and publication policy.
- Cut-time, join-time, cut-refusal and request partner differences, the 1.x side of missing-partner advice, and both sides of zone set keys: see Disagreements.

### Absent from the 1.x snapshot

The 1.x snapshot is partial throughout, so behaviour that depends on these has no fixture. The 1.x remove and cleanup fixtures rest on 1.x test assertions while their code path runs through absent modules.

- Modules: `remove_owned_folder`, `identity`, `missing_folder`, `request_worktree`, `keep_joined_tip`, `save_push_checkpoint`, `plain_remove`, `wrong_branch`, `detached_line`, `new_stored_names`, `idle_sweep`, `known_partners`, `known_request`, `release_member`, `named_live_records`, `live_leads`, `names_request`, `member_joined`, `kept_tip`, `partner_words`, `wuji_partners`, `head_partners`, `commit_objects`, `wuji_status`, `join_view`, `missing_partner_sides`, `behind_zone`, `lib/dan/landing/publication/end_published_set.py`
- Tests under `zone/tests/integration/`: `test_landing_sets.py`, `test_landing_sets_held.py`, `test_landing_set_squash.py`, `test_landing_members.py`, `test_landing_membership.py`, `test_landing_review_sets.py`, `real_requests.py`
- Also: `tests/unit/test_land_tool_check_set_key.py`, and the test helpers `dan.testing.landing_folders` and `real_requests`

## Unresolved CONDITIONS references

In the Dan 2.x landing CONDITIONS files, 27 unresolved references = 6 missing test files (10 references), 16 missing functions, 1 renamed. The records and findings files resolve fully. Test files below are under `tests/unit/`.

### Missing test files (10 references, 6 files)

| Reference | Named by |
|---|---|
| `test_land_queue_carried.py::test_a_set_that_carries_commits_is_refused_before_any_member_is_checked` | queue |
| `test_land_queue_merge.py::test_merge_checked_base` | queue |
| `test_land_queue_restore.py::test_lock_inputs_keep_only_what_the_lock_records` | queue |
| `test_land_queue_journal.py::test_land_next_newest_first` | queue |
| `test_land_queue_journal.py::test_prune_bad_and_landed` | queue |
| `test_landing_queue_removal.py::test_retire_keeps_queued_or_untracked_work` | queue |
| `test_landing_cut_history.py::test_switch_off_cuts_git_worktree_without_creating_zone_folder` | wo_trees |
| `test_landing_cut_history.py::test_git_cut_starts_and_records_at_integration` | wo_trees |
| `test_landing_cut_history.py::test_stale_branch_is_archived_only_when_safe` | wo_trees |
| `test_landing_cut_history.py::test_pull_uses_selected_branch_and_leaves_conflicts_for_resolution` | wo_trees |

### Missing functions

| Reference | Named by |
|---|---|
| `test_land_queue_walls.py::test_check_work_order_lockfiles` | queue |
| `test_land_queue_evidence.py::test_current_units_passes_each_key_at_head` | queue |
| `test_land_repo_tests.py::test_c_d_stage2_uses_configured_unit_folder_and_batches_in_order` | queue |
| `test_landing_validation_stages.py::test_running_batches_ignore_partial_records_and_other_teams` | queue |
| `test_landing_queue_policy.py::test_queue_priority_reads_one_snapshot_and_honors_land_next` | queue |
| `test_landing_request_guards.py::test_retire_raises_security_finding_without_holding_it` | queue |
| `test_landing_request_guards.py::test_orc_git_refusal_precedes_any_merge` | queue |
| `test_landing_request_guards.py::test_git_operations_refuse_workspaces_before_work` | queue |
| `test_landing_stage_boundaries.py::test_build_restores_only_new_changes` | queue |
| `test_landing_stage_boundaries.py::test_lock_requires_changed_input_under_its_directory` | queue |
| `test_landing_stage_boundaries.py::test_stage_records_resource_stop_in_submission_order` | queue |
| `test_landing_interrupted_work.py::test_signal_exit_unwinds_admission_and_restores_handlers` | queue |
| `test_landing_interrupted_work.py::test_restore_only_clean_detached_tip_or_its_set_merge` | queue |
| `test_landing_interrupted_work.py::test_unregistered_retirement_requires_force_or_archives_branch` | queue |
| `test_landing_review_boundaries.py::test_api_notices_go_once_to_affected_zone_and_replace_fixes` | queue |
| `test_landing_workspace.py::test_target_is_not_cloned_and_cargo_target_is` | wo_trees |

### Renamed

| Reference | Now | Named by |
|---|---|---|
| `test_landing_request_guards.py::test_disabled_folder_commands_refuse_before_reading_request` | `test_landing_off_refuses_folder_commands_before_reading_request` | folders |

## Notes for a library author

- The two `sparse path ...` refusal texts are Wuji's wording. The library names the given path and the violated rule in its own words, and the driver checks those rather than Wuji's wording.
- `clean_failure_leaves_order_open_dan2x` shows Dan 2.x leaving an order open after a failed clean; spec section 4 rule 2 rejects that outcome and `apply_tests::failed_clean_still_closes_with_evidence` checks the library's close with failure evidence.
- `cut_partner_conflict_leaves_no_record_dan2x` tests conflict execution, which belongs to Wuji under spec section 1.
- `folder_remove_backup` is not a clean pair: the folder is present in the 2.x case and absent in the 1.x case. 1.x has a local backup step, 2.x only a remote checkpoint. The only 1.x test that reaches a backup goes through an absent module.
- 9 fixtures have an empty `reason_contains`: their tests assert only the refusal.
- The six `membership_` fixtures pin a warning Dan computes from request history. That omission computation is Dan's current behaviour, which spec section 7 rule 1 gives to Wuji, so they carry `"owner": "wuji"` and a ccwkolib suite skips them. ccwkolib stores observed partners only; `known-failures/omitted_partner_revision_read_back` shows that target, backed by the same source test.
- Refusal `exit_code` values (1, 2, 3, 5, 6) are the Dan command exit codes the source tests assert. They are not yet a ccwko contract: spec section 9a fixes no code table and no `rule` ids.
- `records_torn_single_read_is_raised_dan2x` shows a read of one named torn record raising, while spec section 5 rule 2 says "a read skips a record that vanished or is torn". The open list does skip (`records_torn_record_is_skipped_dan2x`). The spec wording needs the designer.
- `need_call_names_first_refused_path` and `need_call_with_refused_path_is_refused` show `need_paths` returning only the first refusal. Spec section 6 rule 2 changes this: every refusal is reported.
- `sets_replacement_set_kept_dan2x` has a one-member set ending an existing set. Naming such a set would be refused under spec section 8 rule 1.
