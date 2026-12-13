# KW-HOME1 handover (2026-12-12)

KW-HOME1 is KY-HOME1 step S4: KWYCKR takes kyckr from KYCKR builds. Part A and B1 are done. B2 deletes the old
backend crates. It is prepared and dry-run tested, but it is NOT cleared by the hub.

## Branch and head

- Work branch `feat/kw-home1-part-b` = `f07e12fc32768b2688eb7783b08e2a155cc5b309` = origin/develop (0 ahead, 0 behind).
  It is pushed, and it has nothing left to merge.
- Handover branch `handover/kw-home1-b2`, from f07e12fc3. It holds one commit: these notes and the B2 files, under
  `handover/kw-home1/`. Notes only: never merge it.
- Worktree `/Volumes/ANVIL/Worktrees/KWYCKR/kw-home1` is clean. Its build folders are already removed.

## Done (with proof)

- B1 (P1-P13, N1, the scaffold change) is on develop as f07e12fc3. Gate logs: `p*-gates-*.log` and `p13-gates.log`
  in this folder.
- B2 plan: `b2/B2-PLAN.md`. It lists the hub decisions, the proofs the gate must show, and what is "Kept on purpose".
- B2 patch: `b2/b2-edits.patch`, 30 files, sha256 43cd2374...5d23. Its base is now KW-PIN1's tip 3e335e79d (the old
  base was 04c86ff43; the old patch is in `b2/base-04c86ff43/`). Between the two bases only the YCKR rev lines changed
  (b431cc55 -> d7a301a1, in Cargo.toml and fuzz/Cargo.toml).
- Apply script: `b2/apply-b2.sh <worktree>` (zsh). Dry run on a clone at 3e335e79d:
  `b2/dryrun-apply-3e335e79d.log`. Result: rc 0; 2 added, 1112 deleted, 28 modified, 17 renamed; nothing unstaged;
  install.ps1 kept CRLF. Nothing was compiled.
- Code notes for rows 534, 520 and 710: `b2/code-notes-534-520-710.md`.
- Keeps proof: `kwyckr-keeps-proof.tsv`, `kwyckr-keeps-summary.md`.
- Launcher checks 6-9 PASS (the hub confirmed): `launch-checks/REPORT.md`. Tickets from them:
  `launch-checks/tickets-kwyckr.md`.
- Other tickets: `tickets/PLAT-kwyckr-lanes-after-b2.md`, `tickets/KY-fuzz-backend-targets.md`,
  `tickets/KW-old-names.md`. YCKR rows: `b2/launcher-rows-for-yckr.md`.

## Left, as slices (each under 2 hours)

B2 may start only when the hub clears it. Its conditions: KW-PIN1 merged; KW-SITE1 merged; the YC-LAUNCH1 launcher
rows proven or decided; PLAT-LANES2 done.

1. **KW-B2a apply (about 30 min).** New worktree from origin/develop after KW-PIN1 and KW-SITE1 have merged. Run
   `zsh apply-b2.sh <worktree>`. If develop moved, regenerate the patch first: copy the moved files into `orig/` and
   `new/`, redo the edit in `new/`, and run
   `git diff --no-index --src-prefix=a/ --dst-prefix=b/ orig new > b2-edits.patch`. Then update the lock files through
   mac-heavy: `cargo update --workspace`, then `(cd fuzz && cargo update -p kwyckr-fuzz)`. Check that only the deleted
   members leave Cargo.lock. Commit and push a backup.
2. **KW-B2b gates (about 90 min, cold build).** Run fmt, check, the three clippy runs, nextest shipped and all-features
   (the full suite, because crates are deleted), rustdoc, cargo deny, and `cargo nextest run -p cohesion-scan`. The
   soak step must start more than 0 tests. Check every proof in B2-PLAN.md. Then the hub decides whether lanes run
   (ask the hub before you queue a Linux or Windows lane).
3. **KW-SITE1 (website tools, about 90 min).** The brief is `b2/KW-SITE1-brief.md` (copied below). It must merge
   before B2, because B2 deletes tachyon-cli (`ty`).
4. **KW-T1 403 after a backend restart (about 60 min).** Ticket 1 in `tickets-kwyckr.md`: backend_forwarder.rs
   `settled` (:154-163) and `forward_with` (:51-55); fix with a shared refusal-marker header.
5. **KW-T2 wrong hint (about 45 min).** Ticket 2: linked_server.rs:60-72. The tests that compare the text are
   frontend_link.rs:90 and frontend_switch.rs:155.
6. **KW-T5 cut lines (about 60 min).** Ticket 5: lines are cut when `eprintln!` has format arguments; use
   `ProductOutput::line`.
7. **Lanes and fuzz.** `tickets/PLAT-kwyckr-lanes-after-b2.md` (for Platform) and
   `tickets/KY-fuzz-backend-targets.md` (for KYCKR). These go through the hub.

## Risks

- Develop moves before B2: the patch base moves, and Cargo.toml hunks fail when the YCKR pin changes. Regenerate
  the patch as in slice 1.
- The YC-LAUNCH1 rows are still open in YCKR. The `Some(BackendLink)` path stays on purpose; review it after
  YC-LAUNCH1 merges.
- B2 needs a cold build: about 20 GiB on ANVIL. Check free space first.
- `scripts/product-binaries.mjs` still reads YCKR_CACHE_DIR, which yckr at 3f7fa623c no longer reads. yckr now finds
  its engines through `launcher.engineCacheDir` in `$HOME/.yckr/config.json`, then `$XDG_CACHE_HOME/yckr`, then
  `$HOME/Library/Caches/yckr`. Fix it in KW-SITE1 or a later slice. Do not add a new environment variable.
- The release questions in `b2/release-notes.md` are still open.
- What still names the deleted crates after B2 stays on purpose: the cohesion-scan ban lists, and the `kyckr-cli`
  package name in product-binaries.mjs.

## Site work for KW-SITE1

The brief is in `b2/KW-SITE1-brief.md`. In short: the website scripts and tests (verify-snippets.mjs,
command-examples, client-examples, ensure-bundle.js, the snippet tests, toolchain-fingerprint.mjs,
sframe-call-macos-test.mjs, and the rust-ci.yml snippets step) stop finding or running `ty` and stop reading TAC_BIN.
Frontend commands use `ProductBinaries.kwyckr()` or `ProductBinaries.chosenKwyckr()`. Commands that need the backend
use `ProductBinaries.wholeApp()`. The 6 `ty ` lines in website/content become `yckr --kw ...`. Tests: `bun --cwd
website test`, `build-content.mjs --check`, one verify-snippets run on a quiet Mac, `cargo nextest run -p
cohesion-scan`, and a proof run with no `target/*/ty` present. The brief names its base as 04c86ff43; use
KW-PIN1's merged tip instead.

## Rules for the next sessions

Heavy jobs: `MAC_HEAVY_COORDINATOR=tachyon-build mac-heavy --owner <session> -- <cmd>`. Pushes to develop only with the
hub's exact command (ls-remote, then `--dry-run`, then `git push --no-follow-tags`). No force push and no tags. No new
`ty` or `fylo` names, no new environment variables, no aliases. Do not change KYCKR, YCKR, BYCKR, MESAIL, DuVay or PaaS.
