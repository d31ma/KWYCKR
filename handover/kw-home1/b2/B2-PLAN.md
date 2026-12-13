# B2 plan: remove the six old crates from KWYCKR (KW-HOME1)

State: prepared only. Nothing in the worktree has changed. Base for the patch: 04c86ff43 (KW-PIN1's head,
fix/kw-pin1-yckr-develop; moved from 5efb50e9d on 2026-12-12, only the YCKR pin lines differed). Apply only after the hub's go, which needs: KW-PIN1 merged into develop, and
PLAT-LANES2 reporting runs 3a and 3b.

## Gate conditions (from the hub)

- KW-PIN1 merged into KWYCKR develop. Then: merge origin/develop into feat/kw-home1-part-b, and run apply-b2.sh.
- The 12 KYCKR rows: done (KYCKR develop 619efa3d3, kw-home1-12-rows.tsv; checked 12 of 12 present).
- The Platform lanes slice: PLAT-LANES2 runs 3a/3b.
- Proof tables: kwyckr-keeps-proof.tsv (219 rows; 625 and 626 open by decision).
- 16 rows answered "yckr" still live in crates/tachyon-cli (bbd428631 reverted their move). Hub decision: KWYCKR owns them; see
  "Hub decisions on the 16 launcher rows" below.

## What B2 does

1. Delete crates: tachyon-cli (81 files), tachyon-core (722), kyckr (55), kyckr-cli (34), kyckr-handler (162),
   kyckr-storage (50). No remaining crate depends on any of them (cargo metadata, checked earlier).
2. Move the 11 behavior-provider fixtures that scripts/behavior-browser-test.mjs (a Tac browser gate) reads from
   crates/tachyon-core/tests/fixtures/behavior/authored/js/server to crates/kwyckr/tests/fixtures/behavior-providers.
3. Fuzz split: package tachyon-fuzz -> kwyckr-fuzz, depends on kwyckr (feature fuzzing). Targets kept:
   template_frontend, native_planner, and a new tac_annotations (the Tac half of yon_annotations, extensions js ts kt
   cs rs swift). Corpus yon_annotations -> tac_annotations (its seeds start with 'Z', which picks js for both lists).
   Removed: handler_frame, yon_annotations, application_config, managed_resource_headers and their corpora (KYCKR
   develop has all four with seeds and jobs). kwyckr::fuzzing loses compile_yon_annotations and
   application_configuration (their helpers live in yckr-source, so nothing in kwyckr becomes dead code).
4. Remove scripts/test-managed-storage.mjs (KYCKR has it) and the two managed-storage CI jobs.
5. rust-ci.yml:
   - removed: managed-storage, managed-storage-desktop jobs; the backend runtime-contract lines; the "emitted
     behavior annotations", "managed repository resources" and "local events" steps (tachyon-core tests, KYCKR's);
     the "Clippy on the shipped feature set" step.
   - `--features shipped` is gone from the workspace clippy, test and nextest lines (no remaining crate has it).
   - `-p kwyckr -p tachyon-core` -> `-p kwyckr` (Swift, Java, sanitizer steps).
   - every `ty` step -> kwyckr: release smoke, companion test (KWYCKR_BIN), Lua runtime build, `types website`,
     event gate build, responsive site (build, preview --static), migration acceptance (KWYCKR_BIN), browser-languages
     build, `doctor website`, compatibility `migrate check`; the stale TAC_BIN of the snippets step is removed;
     /tmp/ty-target -> /tmp/kwyckr-target.
   - soak: `-p tachyon-cli --test it -- phase7_cli::` -> `-p kwyckr-cli`. Finding: phase7_cli lives in kwyckr-cli
     today, so the current soak step runs zero tests.
   - provenance builds `-p kwyckr-cli --bin kwyckr`. Fuzz loop: template_frontend native_planner tac_annotations.
6. fuzz-scheduled.yml: the same three targets.
7. package.json test:release-build: `cargo build --release --locked -p kwyckr-cli --bin kwyckr`.
8. scripts/compat/standalone-rust.mjs: fallback binary target/debug/kwyckr; no TAC_BIN.
9. Release pipeline, kwyckr only (decision 6a): publish.yml, build-artifact.sh and the release scripts. See
   release-notes.md for each step and the open questions.
10. cohesion-scan policy tests: see policy-notes.md.
11. CLAUDE.md: backend described as KYCKR's kyckr; build line and gate without `shipped`; no `ty`.
12. Cargo.lock and fuzz/Cargo.lock: regenerated in the gated build (cargo update --workspace; in fuzz, the renamed
    package). Through mac-heavy, logged.
13. Docs that describe the current tree (not ADR history): README.md, NOTICE, docs/SUPPORT_TIERS.md,
    docs/MANAGED_STORAGE.md, docs/SELF_HOSTED_RUNNERS.md, docs/architecture/OVERVIEW.md,
    docs/BEHAVIOR_ANNOTATIONS.md, docs/testing/touch-x-run-y.md, docs/ENGINEERING_STANDARDS.md, docs/CUTOVER.md,
    CHANGELOG.md (one entry). ADRs and phase evidence records stay as history.

## Files

- b2-edits.patch: `git diff --no-index` of orig/ to new/ (apply with `git apply --3way -p2 --index`).
- apply-b2.sh: checks a clean worktree, moves fixtures, splits fuzz, removes the crates, applies the patch. It does
  not build, commit or push.
- orig/ and new/: the files at 5efb50e9d and their edited copies.
- refs.txt, ty-refs.txt: every reference to the six crates and to `ty` outside them at 5efb50e9d.

## Gates for the B2 commit

fmt; clippy all features; clippy default; doc; deny (Cargo.toml and Cargo.lock change); nextest full workspace,
default features and all features (B2 changes the workspace and Cargo.lock, so the full suite runs); cohesion-scan
policy tests; `cargo fuzz build` of the three targets if the nightly toolchain is installed (else named as not run).
Linux and Windows lanes: ask the hub first. Act dry run of the changed workflows: release-gate level 3, later.

## Names that stay after B2 (not removed by B2; for the names ticket KW-old-names.md)

- crates/kwyckr/src/compiler.rs test a_rebuilt_ty_gets_a_new_build_id_for_route_reuse (a temp file named ty).
- TAC_BIN fallbacks in scripts/android, scripts/ios, scripts/windows, scripts/linux, scripts/native and
  scripts/product-binaries.mjs (a warned, deprecated alias; removing it is a separate slice).
- ty-* temp folder names in scripts/linux, scripts/windows; scripts/windows/self-restart.py and signal-lifecycle.py
  (they name ty.exe; Windows release-extras gates).
- All /.tachyon/*, data-tachyon-environment, tachyon-compression, TAC_* variables.

## Gap found while preparing: the website tools still run `ty` (proposed pre-B2 slice KW-SITE1)

These keep working today because tachyon-cli still builds `ty`; after B2 they fail. They do not depend on the delete,
so they can be ported and proven before B2, while `ty` still exists:
- website/scripts/verify-snippets.mjs (findBuiltBinary looks for target/*/ty; TAC_BIN). It runs `serve` with a backend,
  `bundle`, `test`, `init --tac --yon`, `types`: needs kwyckr for frontend commands and ProductBinaries.wholeApp for
  the backend ones. Used by the CI snippets shards and release-extras.
- website/tests/helpers/ensure-bundle.js (newest of release/ty, debug/ty), website/tests/client-examples.test.js:60,
  website/tests/command-example-run.test.js and command-examples.test.js (expect program `ty`: the shown commands).
- scripts/native/sframe-call-macos-test.mjs:17 (fallback debug/ty).
- crates/kwyckr/src/hot_update.rs:360 lists "target/debug/ty" as ignored output (harmless; names ticket).
Recommendation: KW-SITE1 lands after KW-PIN1 and before B2; B2's gate then runs the snippets job once on the Mac.

## Sub-agent results folded in

- release-notes.md: release pipeline kwyckr-only (publish.yml, build-artifact.sh, lifecycle-drill.sh, install.sh,
  install.ps1, build-lua-runtime.mjs usage text). rust-ci release-lifecycle now installs kyckr and the launcher before
  the drill; its artifact is kwyckr-<os>. Open questions are listed there (first kwyckr-only release has no previous
  kwyckr archive to upgrade from; installers' default version; release title "Tachyon").
- policy-notes.md: cohesion-scan tests. Checked after: every positive `contains` literal in repository_policy.rs
  matches the new files or a kept file (check_literals.py; 7 hits outside the sample all found in kept files).
  Fixed by me after the agents: installer literals (.kwyckr.download, $dest/kwyckr).

## Hub decisions on the 16 launcher rows (2026-12-12)

- 520 MOVE: kwyckr-cli tests/it/api_cli.rs `cache_status_and_clean_work_on_the_cache_dir_of_the_machine_settings`;
  B2 makes its clean-message check at least as strict as the old tachyon-cli test.
- 534 GONE WITH ITS CODE: after B2 nothing but tests calls kwyckr's BackendProcess, BackendAbsence::Restarting and
  BackendSwitch::go_down (every real caller is in crates/tachyon-cli, backend_supervisor.rs). B2 removes them and the
  code only they used (code-notes-534-520-710.md, b2-deletions-534.txt). Proof that the launcher gives back a backend
  start failure: YCKR crates/yckr/tests/supervision.rs:443 when_the_backend_cannot_start_the_frontend_never_starts.
- 702 GONE: YCKR 0c21ea9 refuses `--kw --k` for production (LauncherRefusals::COMBINED_PRODUCTION). The
  NODE_ENV=production note goes to YC-LAUNCH1.
- 703, 708 COVERED in YCKR (supervision.rs:408, :647). 706, 709 partial: missing checks go to YC-LAUNCH1.
- 511, 512, 544, 545, 546, 547, 707, 711: YCKR launcher behaviour, to YC-LAUNCH1 (launcher-rows-for-yckr.md).
  B2 waits until they are proven or decided.
- 710: in B2 (my choice; B2 already changes the backend-absence code, and the test proves the 503 path that stays):
  kwyckr-cli test `kwyckr_serve_keeps_pages_and_answers_503_while_its_backend_is_down`.
- KW-SITE1: its own slice after KW-PIN1 and before B2 (KW-SITE1-brief.md).

## Proofs the B2 gate must show

- The soak step `cargo test --locked -p kwyckr-cli --test it -- phase7_cli:: --test-threads=1` starts more than 0
  tests (count from the log), since today's `-p tachyon-cli` form starts 0.
- The 520 and 710 tests pass; the reworked backend forwarder and pool tests pass.
- clippy -D warnings shows no dead code after the 534 removal.
- Release open questions stay in release-notes.md for the release session; they do not block B2.

## Dry run of apply-b2.sh (2026-12-12, base 04c86ff43)

- A throwaway `git clone --shared --no-checkout` of the shared clone under b2/dryrun-clone, checked out at 04c86ff43,
  then `./apply-b2.sh <clone>`: every step passed, the patch applied cleanly (dryrun-apply.log). Index: 2 added,
  1112 deleted, 28 modified, 17 renamed; no unstaged change; install.ps1 keeps its CRLF (the script applies the patch
  to the index and refreshes the working files from it, because .gitattributes checks out *.ps1 with CRLF).
- Left that name the deleted crates, all on purpose: the ban lists in tools/cohesion-scan/tests/split_rules.rs and
  repository_policy.rs, and `kyckr-cli` as the package that scripts/product-binaries.mjs installs from KYCKR.
- Not built: Cargo.lock is not updated yet and nothing was compiled. The clone was removed after the run.
- The StartStop type also goes (the code agent found no user outside the removed code; a whole-word search at
  04c86ff43 confirms it). BackendSwitch::point_to, port() and address() go too (only tachyon-cli and tests used them).

## Kept on purpose (hub, 2026-12-12)

- kwyckr's `FrontendLinks.backend: Some(BackendLink)` path, with `BackendSwitch::point_to_address`: kwyckr-cli
  always passes `None` today, so only kwyckr's own tests reach it. It stays: it is the frontend's way to start linked
  to a known backend, and YC-LAUNCH1 may use it for row 711 (pages keep working while the backend is down; hub
  decision: restore). Review after YC-LAUNCH1 merges. Removing it is not B2's scope.
