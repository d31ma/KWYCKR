# PLAT ticket: KWYCKR lanes after B2 (no `shipped` feature)

Written by KW-HOME1, 2026-12-12, read-only facts. KW-HOME1 does not change ~/.local.

## Problem

B2 deletes crates/kyckr-cli and crates/tachyon-cli. They are the only two KWYCKR crates with a `shipped` feature
(`grep -l '^shipped' crates/*/Cargo.toml`). After B2, every `cargo ... --workspace --features shipped` on a KWYCKR
commit fails with "none of the selected packages contains these features: shipped".

## Lines that use it (as of 2026-12-12)

- ~/.local/share/tachyon-ci/vm-gate-linux.sh
  - 120: `step clippy-shipped cargo clippy --workspace --all-targets --features shipped --locked -- -D warnings`
  - 124: `step ruby-runtime cargo test --workspace --features shipped --locked --lib -- --exact tac_ruby::tests::the_runtime_is_built_once_into_the_user_cache_and_never_into_the_project`
  - 133: `step test cargo nextest run --workspace --all-targets --features shipped --locked --no-fail-fast --test-threads ${TEST_THREADS:-6} "${FILTER_ARGS[@]}"`
- ~/.local/share/tachyon-ci/vm-gate-windows.ps1
  - 163: `Step clippy-shipped { cargo clippy --workspace --all-targets --features shipped --locked -- -D warnings }`
  - 167: `Step ruby-runtime { cargo test --workspace --features shipped --locked --lib -- --exact tac_ruby::tests::... }`
  - 172: `Step test { cargo nextest run --workspace --all-targets --features shipped --locked --no-fail-fast --test-threads $Threads @FilterArgs }`
- ~/.local/bin/tachyon-ci (Mac lane)
  - 451: `step clippy-shipped cargo clippy --workspace --all-targets --features shipped --locked -- -D warnings`
  - 452: `step ruby-runtime cargo test --workspace --features shipped --locked --lib -- --exact \`
  - 454: `step test cargo nextest run --workspace --all-targets --features shipped --locked --no-fail-fast $filter_args`
- Already fine, no change: release-extras.zsh (it checks for crates/tachyon-cli and builds kwyckr with -p kwyckr-cli;
  line 804 adds --features shipped only when crates/kyckr-cli has it). The storage step already handles a tree without
  crates/tachyon-core (PLAT-LANES1, lines 147/188/469).

## Form after B2 (proposal)

Decide once per lane, from the checked-out tree:

    SHIPPED=(); grep -q '^shipped *=' crates/*/Cargo.toml 2>/dev/null && SHIPPED=(--features shipped)

- clippy-shipped: with SHIPPED, run as today. Without it, print
  `skipped: no crate has a shipped feature (clippy-default covers the same build)` and pass (rc 0). The step stays in
  the summary so lane-verify does not report a missing step.
- ruby-runtime and test: use "${SHIPPED[@]}" in place of `--features shipped`. On a KWYCKR commit after B2 that is the
  default feature set, the same build the release uses (kwyckr has no optional features that the release turns on).
- Windows: the same with `$Shipped = @(); if (Select-String -Quiet -Pattern '^shipped *=' crates\*\Cargo.toml) { $Shipped = @('--features','shipped') }`.
- Test floor: a full KWYCKR suite without crates/tachyon-core keeps `TACHYON_CI_KWYCKR_NOCORE_MIN_TESTS` (2700). The
  four KWYCKR packages that stay ran 3,454 tests on 2026-12-06 (batch 3, Mac), so the floor holds.
- KWYCKR's own CLAUDE.md gate (`--features shipped` lines, `cargo build ... -p tachyon-cli --features shipped`) changes
  inside the B2 commit; KW-HOME1 does that.

## Proof wanted

A tachyon-ci run on the B2 tip (a branch, before the push), all three lanes, with the step list unchanged and
`clippy-shipped` reported as skipped. Until this lands, B2 must not be pushed.
