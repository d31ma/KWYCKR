# B2: cohesion-scan policy tests

Base: 5efb50e9d. Edited copies: `new/tools/cohesion-scan/tests/{repository_policy,split_rules,stdio_rules}.rs`
(originals in `orig/`). All three pass `rustfmt --check` with the repo's rustfmt.toml settings. Nothing was built or
run with cargo. The checks below were done by reading the files and by small Ruby scripts in this folder
(`check_rustci.rb`, `check_publish.rb`, `check_ts_rule.rb`) against `new/`.

Other files under tools/cohesion-scan: no change needed. `git grep` finds no name of the six crates or `ty` in `src/`,
`Cargo.toml`, `tests/ceilings.rs` or the four BASELINE files.

## stdio_rules.rs

| Test | Result | Reason |
| --- | --- | --- |
| stdout_is_written_only_in_the_listed_files | changed | `CRATES` is now kwyckr-cli, kwyckr, kwyckr-migrate. `STDOUT_FILES` lost the 3 kyckr-cli entries (handler_command.rs, kyckr_command_line.rs, server_test_command.rs); 15 entries stay, all in kwyckr-cli or kwyckr. The backend_process.rs entry stays (the file stays in kwyckr and still calls `io::stdout()`); only its reason changed from "ty's backend process output, used by tachyon-cli only" to "backend process output relayed to stdout by default". |
| every_child_start_sets_stdin_and_stdout_or_is_listed | changed | `CHILD_STARTS` lost the 3 kyckr-handler entries (cache.rs::process_is_live, gateway.rs::start_command, runtime_identity.rs::spawn); the 3 kwyckr entries stay. |
| an_unguarded_tokio_output_is_found, a_tokio_output_with_its_streams_set_is_not_found, every_listed_exception_has_a_reason | kept | No crate names. |

The lists stay exact: at 5efb50e9d they matched the 7 crates; the found set is per file, and B2 changes in kwyckr only
remove two fuzzing functions (compiler.rs, fuzzing.rs) that write nothing and start no process.

## split_rules.rs

| Test | Result | Reason |
| --- | --- | --- |
| a_failed_cargo_metadata_shows_its_exit_code_and_error_text | kept | |
| every_path_dependency_is_a_workspace_member | kept | |
| an_outside_path_dependency_names_the_package_the_dependency_and_the_path | kept | |
| kwyckr_cli_reaches_neither_kyckr_nor_kyckr_cli | removed | Both targets are deleted; the path graph only sees workspace members, so the rule can no longer fail. Replaced by the new test below. |
| kyckr_cli_reaches_neither_kwyckr_nor_kwyckr_cli | removed | Guards a deleted crate. |
| kyckr_storage_reaches_no_frontend_or_backend_crate_above_it | removed | Guards a deleted crate. |
| kyckr_handler_reaches_no_frontend_or_backend_crate_above_it | removed | Guards a deleted crate. |
| kwyckr_migrate_reaches_no_backend_crate | removed | Every banned crate is deleted; replaced by the new test below. |
| the_kwyckr_and_kyckr_libraries_never_reach_each_other | removed | kyckr is deleted; replaced by the new test below. |
| only_the_transition_crates_reach_both_products | removed | The transition crates (tachyon-cli, tachyon-core, "removed at S7") are what B2 deletes; no crate can reach kyckr any more. |
| kyckr_cli_source_starts_no_process_and_names_no_frontend | removed | Guards a deleted crate. |
| no_workspace_package_depends_on_a_backend_crate | new | Keeps the split rule for the crates that stay: no workspace package may declare a dependency (path, git or registry; normal, dev or build) named kyckr, kyckr-cli, kyckr-handler, kyckr-storage, tachyon-core or tachyon-cli. KYCKR now lives in d31ma/KYCKR, so a git dependency is the way the rule could break, and the old path-graph tests could not see it. Passes on the B2 tree (only tachyon-compression has a matching prefix, and it is not on the list). Drop it if you want a pure removal. |
| kwyckr_cli_source_starts_no_process_but_kill_or_tasklist | kept | |
| kwyckr_cli_source_names_no_backend_crate_or_launcher | kept, list unchanged | Text bans in kwyckr-cli's source. `kyckr::`, `kyckr_cli`, `tachyon_core`, `tachyon_cli` still catch a git or registry dependency on the separate products; the launcher names still apply. |

Helpers removed because nothing uses them after the removals (clippy -D warnings would fail on dead code): `load`,
`package_names`, `dependency_edges`, `path_dependencies`, `reached`, `ids_named`, `name_of`, `reaches_any`,
`reaching_both_products`, the struct fields, the consts KWYCKR, KYCKR, KYCKR_CLI, KYCKR_STORAGE, KYCKR_HANDLER,
KWYCKR_MIGRATE, TACHYON_CORE, TACHYON_CLI, TRANSITION, KYCKR_CLI_BANNED, and the `BTreeSet` import. Added:
`BACKEND_CRATES`, `backend_dependencies`, `backend_dependencies_of`, `dependency_names`.

## repository_policy.rs

| Test | Result | Reason |
| --- | --- | --- |
| a_local_gate_builds_the_release_binary_with_the_shipped_features | changed, renamed `a_local_gate_builds_the_release_binary` | The line is now `build --release --locked -p kwyckr-cli --bin kwyckr` in build-artifact.sh `(...)`, package.json test:release-build and rust-ci.yml `cargo auditable ...`. All three match `new/`. |
| ci_takes_kyckr_from_kyckr_at_one_full_pinned_commit | changed | Kept; added: publish.yml must not contain `-p kyckr-cli` (B2 ships kwyckr only). See open point 1. |
| every_phase7_fuzz_boundary_has_a_target_seed_and_ci_campaign | changed | Targets are template_frontend, native_planner, tac_annotations, in fuzz/Cargo.toml, fuzz_targets, corpus (tac_annotations comes from apply-b2.sh's `git mv` of yon_annotations), the rust-ci.yml loop and the fuzz-scheduled.yml matrix. All match `new/`. |
| every_job_testing_tachyon_core_installs_typescript_first | changed, renamed `every_job_testing_kwyckr_installs_typescript_first` | The rule still has a target: kwyckr now holds the TypeScript compiler code (`compiler/typescript_compiler.rs`, tac.ts emission) whose lib tests need the pinned tsc. `tests_tachyon_core` became `tests_kwyckr`: a cargo test/nextest/llvm-cov line with `-p kwyckr` (as a whole word pair, so kwyckr-cli's soak line does not count) or `--workspace`. On the new rust-ci.yml it finds the same 4 jobs as before (native, macos-native, sanitizers, coverage), each installs TypeScript first; `checked >= 4` stays. |
| the_clients_folder_is_named_only_where_it_stays_an_alias | changed | The scanned folders were in tachyon-core and tachyon-cli (they would no longer exist, so the test would error). It now scans every `.rs` under `crates/` plus `scripts/*.mjs`. The allowed list is the three files that name the alias at 5efb50e9d: kwyckr-migrate `src/migrate.rs`, `src/migrate/fix/route_tests.rs`, kwyckr `src/template/service.rs` (checked with git grep; no other file under crates or scripts names it). |
| every_lifecycle_drill_installs_node_and_bun_before_it_runs | changed (message only) | "the sample app's ty start" -> "the sample app's start". Both jobs still pass on `new/`. |
| the_snippet_job_builds_ty_with_the_shipped_feature_set | changed, renamed `the_snippet_job_runs_the_release_build_of_kwyckr` | Checks the snippets step builds `cargo build --release --locked -p kwyckr-cli --bin kwyckr` (followed by install-kyckr), runs verify-snippets with `KWYCKR_BIN: .../target/release/kwyckr`, and build-artifact.sh builds the same line. See open point 3. |
| the_shipped_feature_set_is_what_ci_tests | changed, renamed `ci_tests_the_default_feature_set_that_releases_build` | `shipped` and crates/tachyon-cli/Cargo.toml are gone; releases build kwyckr-cli with default features. Checks the default-feature nextest and clippy lines and the Linux all-features nextest line in rust-ci.yml. |
| every_dispatch_path_reaches_the_route_guard_or_is_declared_public | removed | Reads only crates/kyckr/src/server; the rule belongs to KYCKR now. `function_bodies` stays (used below). |
| the_published_api_reference_shows_only_what_the_route_guard_allows_anonymously | changed | The kwyckr checks stay (api_reference.rs `published_files` / `shown_without_sign_in`, site_build.rs baseline check). The read of crates/kyckr/src/server/route_guard.rs is removed; KYCKR keeps that test with its route guard. |
| completed_phase_acceptance_is_enforced_by_ci_and_documentation | changed | Smoke line is now `cargo run --release --locked -p kwyckr-cli --bin kwyckr -- --version`. |
| all other tests (document link parsers, foundation documents, release inputs, ADRs, pinned actions, workflow folder and YAML parse tests, site zip name, old site zip, token-minting job, env namespaces, legacy tree, kwyckr repository names, tag-gated release, publish dry run, signatures, foundation links, toolchain, CI only for develop/release, self-hosted runners, browser gates) | kept | No deleted crate or `ty` build line. String checks against rust-ci.yml, publish.yml and fuzz-scheduled.yml in `new/` were verified with the Ruby scripts. |

## Names that stay in the changed files

- split_rules.rs `BACKEND_CRATES` and `KWYCKR_CLI_BANNED`: `tachyon-core`, `tachyon-cli`, `tachyon_core`,
  `tachyon_cli`, `kyckr*`. They are banned names, so they must be spelled out.
- repository_policy.rs `tachyon-site`, `tachyon-site-deploy-production`: the old site zip ban and the deploy role name.
- `types/tachyon-env.d.ts`: a file that stays in the tree.
- `d31ma/tachyon`, `d31ma/TACHYON/releases/download`, `d31ma/Tachyon`: old repository names that must not return.
- `vars.TACHYON_SELF_HOSTED`, `vars.TACHYON_SELF_HOSTED_ANDROID`, runner label `"tachyon"`: repository variables and
  runner labels in rust-ci.yml, unchanged by B2.
- install.sh `.ty.download.XXXXXX` and `$dest/ty`: install.sh is not changed by B2 and still installs `ty`. See open
  point 2.
- `kyckr`, `install-kyckr.mjs`, `backendRevision`: KYCKR is a separate product that CI installs from its pin.

## Open points for the B2 commit

1. The current `new/.github/workflows/publish.yml` still has `cargo auditable build ... -p kyckr-cli --bin kyckr
   --features shipped` (line 221). The new publish.yml guard fails until the release agent's rewrite removes it.
2. install.sh (asset `ty-<os>-<arch>`, installs `$dest/ty`) and install.ps1 are not in B2's file list. If the release
   ships only kwyckr assets, the installers break, and `stable_release_is_tag_gated_and_fail_closed` must then change its
   two `ty` lines to the new names.
3. website/scripts/verify-snippets.mjs is not in `new/`. It reads only `TAC_BIN`, or looks for `target/{debug,release}/ty`,
   and stops with "Build this checkout first or set TAC_BIN". B2 removes TAC_BIN from the snippets step and no ty is
   built, so the snippets job will fail unless verify-snippets.mjs learns KWYCKR_BIN (or the step keeps a TAC_BIN that
   points to kwyckr).
4. `foundation_document_links_resolve_locally` will fail: docs/BEHAVIOR_ANNOTATIONS.md lines 1761-1941 have 12 relative
   links into crates/tachyon-core/tests/fixtures/behavior. That file is in plan item 13 (docs agent).
5. After B2, kwyckr's `BackendProcess` (page_server/backend_process.rs) has no production caller (only tachyon-cli used
   it). Its stdio entry stays because the file stays; removing the type is a separate slice, and then the entry goes.
6. The four cohesion ceilings (BASELINE 679, DUPLICATION 24, FILE_NAME 76, STRUCTURE 899) still pass because they are
   upper limits and B2 only removes code. Lower them to the new totals after the gated build runs the scan, if you want
   the ratchet tight.
