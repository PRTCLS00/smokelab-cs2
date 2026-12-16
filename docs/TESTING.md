# Testing results

Run on 2026-12-16 in a Linux build container (Ubuntu 24.04, Rust 1.97, Node 22).

## Summary

| Check | Result |
|---|---|
| Rust unit tests (`cargo test`) | 30 passed, 0 failed |
| Rust lint (`cargo clippy --all-targets`) | 0 warnings |
| Windows target compile check (`cargo check --target x86_64-pc-windows-gnu`) | passed (covers the Windows-only focus and registry code) |
| TypeScript typecheck (`tsc --noEmit`, strict) | passed |
| Frontend tests (`vitest`) | 4 passed |
| Production frontend build (`vite build`) | passed |
| App launched for real (Linux debug build under a virtual display) | passed: dashboard, maps, instant grid, lightbox, lineup page render |
| End-to-end GSI | passed: a simulated CS2 POST with `round.phase=freezetime`, team T, `de_ancient` opened the Ancient T grid and showed "CS2 connected"; `freezetime → live` hid the window |

Not yet tested here: the Windows installer itself and real CS2 traffic on Windows. The "Windows build" GitHub
Actions workflow builds and tests on `windows-latest`; its first run happens when the code is pushed.

The UI checks used a throwaway profile with rows labelled "TEST" in a temp folder. Nothing from it ships.

## Rust tests

```
test cs2::tests::parses_library_folders ... ok
test cs2::tests::writes_cfg_only_into_existing_folder ... ok
test db::catalog::tests::resolves_gsi_map_names ... ok
test db::catalog::tests::spawn_upsert_is_keyed_by_number ... ok
test db::coverage::tests::empty_database_reports_zero_everywhere ... ok
test db::coverage::tests::spawn_without_verified_instant_is_reported ... ok
test db::learning::tests::dashboard_counts_start_at_zero ... ok
test db::learning::tests::attempts_update_progress_and_overview ... ok
test db::learning::tests::exam_pick_respects_map_and_exclusion ... ok
test db::lineups::tests::setpos_parsing ... ok
test db::lineups::tests::instant_requires_spawn_and_status_is_validated ... ok
test db::packs::tests::duplicate_geometry ... ok
test db::lineups::tests::media_is_copied_and_measured ... ok
test db::lineups::tests::create_filter_and_detail ... ok
test db::lineups::tests::verify_then_new_map_version_flags_revalidation ... ok
test db::packs::tests::rejects_bad_packs ... ok
test gsi::tests::auth_and_cfg ... ok
test gsi::tests::ct_side_and_warmup_are_ignored_by_default ... ok
test gsi::tests::manual_toggle_prevents_auto_hide ... ok
test gsi::tests::spectated_player_team_is_not_trusted ... ok
test gsi::tests::t_freezetime_shows_then_live_hides ... ok
test db::tests::migrations_apply_and_seed_maps ... ok
test settings::tests::defaults_generate_token_and_persist ... ok
test srs::tests::ease_never_below_floor ... ok
test srs::tests::failure_resets_and_lowers_ease ... ok
test srs::tests::new_lineup_is_unlearned ... ok
test srs::tests::successes_progress_to_mastered ... ok
test db::tests::reopening_is_idempotent ... ok
test settings::tests::unknown_fields_fall_back_to_defaults ... ok
test db::packs::tests::export_then_import_roundtrip_dedupes ... ok
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
