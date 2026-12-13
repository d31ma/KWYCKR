# KW ticket: old names in KWYCKR (what B2 removes, what needs a rename slice)

Written by KW-HOME1, 2026-12-12. Rule: no `ty`/`fylo`/`tachyon` names in new code, no aliases.

## Gone with B2 (the crates or files are deleted)

- `tachyon-core`, `tachyon-cli` (crates, Cargo.toml members and path dependencies, fuzz/Cargo.toml's dependency,
  Cargo.lock entries).
- `ty` as a binary: crates/tachyon-cli's `[[bin]] name = "ty"`; B2 also changes the release build that makes it:
  scripts/release/build-artifact.sh:42, rust-ci.yml:1678, package.json `test:release-build`,
  tools/cohesion-scan/tests/repository_policy.rs:176. After B2 KWYCKR releases ship kwyckr only (hub 6a).
- `tachyon_core` and `tachyon_cli` in tools/cohesion-scan/tests/split_rules.rs and repository_policy.rs
  (`tests_tachyon_core`, `every_job_testing_tachyon_core_installs_typescript_first`, the crates/tachyon-core path list).
- `kyckr-handler` and `kyckr-storage` in tools/cohesion-scan/tests/stdio_rules.rs and split_rules.rs.
- rust-ci.yml jobs with `-p tachyon-core` (lines 1106-1172, 1614-1628, 1650) and the behavior fixture paths under
  crates/tachyon-core; scripts/behavior-browser-test.mjs:45 and scripts/test-managed-storage.mjs:60-62.
- The fuzz package name `tachyon-fuzz` (fuzz/Cargo.toml) becomes `kwyckr-fuzz`.

## Stay in kwyckr after B2: need a rename slice (behavior visible to users or apps)

| Name | Where | Why it needs care |
|---|---|---|
| `/.tachyon/hot`, `/.tachyon/live`, `/.tachyon/live-reload.js`, `/.tachyon/diagnostics`, `/.tachyon/topics/` | yckr_serve::framework_paths::FrameworkPaths (YCKR), used by kwyckr page_server and live-reload.js:3 | The paths come from YCKR, so the rename starts in YCKR, then the pin; the browser client and every app page use them |
| `.tachyon/apps.json` | kwyckr page_server/public_assets.rs:17 | A build output file name |
| `data-tachyon-environment` | kwyckr page_server/static_files.rs:49 and error_page.rs:74; read by template/tac-client.js (pageContext) | Set on <body> by the dev server; apps read it through pageContext |
| `data-tachyon-error-page`, `tachyonHot`, `tachyon-hot-diagnostics`, `tachyon:hot-update` | error_page.rs:74, live-reload.js:4 and :94 | Live-reload client names |
| `__tachyon_client_exchange__`, `tachyon-client-paths` | kwyckr client runtime and test preload (client_tests_preload.mjs:20) | Browser global names |
| `tachyon_clipboard_*` | kwyckr native/windows_browser_apis.c | Internal C names only, no user effect; rename freely |
| `ty` in test expect messages (`expect("ty starts")`) | kwyckr-cli tests release_cli.rs, ios_device_cli.rs, macos_release_cli.rs, native_architecture_cli.rs | Text only |
| `TAC_*` and `YON_*` settings | many | Tac and Yon are current product words, not old names; listed only so nobody renames them by mistake |

## Kept on purpose

- crates/kwyckr-cli/tests/fixtures/scaffold-26.36.01 (an old project the upgrade test reads).
- kwyckr-migrate's advice about old `ty` names (name_advice.rs, env_names.rs, fix/env_example.rs).
- ADRs, phase plans and evidence docs (history).

## Size of the rename slice

The table above is a sample. On develop 348451a38, `git grep -n -i tachyon -- crates/kwyckr crates/kwyckr-cli
crates/kwyckr-migrate` finds 6485 lines in 672 files (code, tests and fixtures). Other browser-visible names in the
client scripts: the `tachyon-development-origin` meta, the `tachyon_hot` query, `__tachyonTac`, the `tachyon-view`
and `tachyon-shell` element ids, `/.tachyon/tac-shell.js`, `/.tachyon/shell.json` and the `tachyon:rendered` event
(live-reload.js, template/tac-client.js). A rename slice needs a plan agreed with YCKR (FrameworkPaths) and a migrate
rule for apps that read these names.
