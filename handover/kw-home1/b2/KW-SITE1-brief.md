# KW-SITE1: the website tools run kwyckr and the whole app, not `ty`

Repository: KWYCKR. Base: origin/develop after KW-PIN1 has merged (KW-PIN1's head is 04c86ff43 today). Worktree on
ANVIL from origin/develop, branch `feat/kw-site1`, own CARGO_TARGET_DIR `/Volumes/ANVIL/Builds/targets/kw-site1`, logs
in `/Volumes/ANVIL/Logs/KWYCKR/kw-site1/`. Heavy jobs only through
`MAC_HEAVY_COORDINATOR=tachyon-build mac-heavy --owner kw-site1 -- <cmd>`.

## Goal

Today several website scripts and tests find or build the old `ty` binary (crate tachyon-cli). The B2 change (KW-HOME1)
deletes tachyon-cli, and then these tools fail. This slice moves them to the current products while `ty` still exists,
so the move is proven before the delete:
- frontend commands (bundle, build, types, test of the client, init of the client) run `kwyckr`, found through
  `ProductBinaries.kwyckr(profile)` / `ProductBinaries.chosenKwyckr()` in scripts/product-binaries.mjs;
- commands that need the backend (serve with server routes, server tests, `init --tac X --yon Y`) run the whole app
  through `ProductBinaries.wholeApp(profile)` (yckr launcher plus the kyckr that `scripts/ci/install-kyckr.mjs`
  installs), as scripts/run-site.mjs already does.
No new environment variable, no alias for an old name, and no `ty`, `tachyon` or `fylo` in new names or messages.
TAC_BIN is not read by the changed tools (KWYCKR_BIN is the variable; ProductBinaries already handles it).

## Files (at 04c86ff43)

- website/scripts/verify-snippets.mjs: findBuiltBinary (target/*/ty, line 161-170), findCheckedBinary (TAC_BIN,
  173-177), every `runCommand(Settings.binary, ...)` and `withServer(Settings.binary, ['serve', ...])` call (about 763,
  789, 893, 1084, 1248, 1558-1560, 1607, 1623, 1829, 1844, 1951), the fingerprint entry named 'ty' (1952). Each call
  goes to kwyckr or to the whole app, by what the command needs.
- website/scripts/command-examples.mjs:14 (`products` set has 'ty'), website/tests/command-examples.test.js (68, 146):
  the shown commands. Decide with the content: website/content has 6 lines that start with `ty `; move them to
  `yckr --kw ...` / `yckr --kw --k ...` and drop 'ty' from the set.
- website/tests/command-example-run.test.js (64, 136: fake product 'ty').
- website/tests/client-examples.test.js (60, 209: finds or `cargo run --bin ty`).
- website/tests/helpers/ensure-bundle.js (92, 96: newest of release/ty, debug/ty, else `cargo run --bin ty`).
- website/tests/snippet-cache.test.js:96 and snippet-scratch.test.js:63 (TAC_BIN in the test environment).
- website/scripts/toolchain-fingerprint.mjs:14 (ignored settings list names TAC_BIN; remove it if nothing sets it).
- scripts/native/sframe-call-macos-test.mjs:17 (fallback `debug/ty`; fallback to the debug kwyckr).
- .github/workflows/rust-ci.yml snippets step: drop `TAC_BIN: .../target/debug/ty` (KW-HOME1's B2 patch drops it too;
  whoever lands first keeps it, the other rebases).

Out of scope: crates/tachyon-cli itself (B2 deletes it), the TAC_BIN fallbacks in scripts/android, ios, windows,
linux (a later names slice), the release pipeline (B2), docs pages about installing `ty` (release slice).

## Tests

- `bun --cwd website test` (the website unit tests, including the changed ones).
- `node website/scripts/build-content.mjs --check`.
- `node website/scripts/verify-snippets.mjs` on this Mac, once, after a quiet Mac check (the readiness limits fail
  beside other heavy jobs; rerun alone). It must select kwyckr and the whole app, print the products it uses, and
  pass. Name in the report how many snippets ran and passed.
- The Rust gates the repo asks for when only scripts change: `cargo fmt --check` is enough unless Rust files change;
  run `cargo nextest run -p cohesion-scan` (the repository policy tests read workflows and scripts).
- Proof that `ty` is no longer used: with no `target/*/ty` present (use a fresh CARGO_TARGET_DIR without a `ty`
  build), the website tests and the snippet run still pass.

## Done

- No file in the list finds, builds or runs `ty`, and none reads TAC_BIN.
- The tests above pass; logs with rc lines in the log folder.
- Fast-forward to KWYCKR develop only with the hub's exact command (ls-remote, dry run, `git push --no-follow-tags`).
- Report: tip, base, gate log, snippet counts, and every remaining `ty` name in the changed files with the reason.
