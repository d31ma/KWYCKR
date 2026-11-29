# ADR 0149: Tac and Yon Build in Their Own Crates

- Status: Accepted
- Date: 2026-11-29
- Requested by: the TACHYON split into KWYCKR and KYCKR (ticket TAC-SPLIT)

## Context

Until now `tachyon-core` held all of Tachyon's library code: the Tac side
(the web compiler, page server, native apps, scaffold, client tests and the
Tac language runtimes) and the Yon side (handlers, the server, storage and
the Yon doctor). The two sides are to become two products, KWYCKR for Tac
and KYCKR for Yon. They can only be released apart if their code builds
apart.

Step 4 of the split gathered every piece of code that needs both sides into
`tachyon-core`'s `joined` module and its `tests/it` suite. After that step no
other production or test code on one side used the other side.

## Decision

The library code lives in three crates:

- `crates/kwyckr` holds the Tac side: `client_tests`, `companion`,
  `compiler`, `composed_types`, `migrate`, `native`, `page_server`,
  `project_discovery`, `scaffold`, `tac_dart`, `tac_doctor`, `tac_lua`,
  `tac_python`, `tac_ruby`, `tac_web`, `template`, `tool_setup`,
  `wasm_release_note`, `wasm_release_step`, `web_runtime` and `fuzzing`, with
  the test fixtures that only these modules read.
- `crates/kyckr` holds the Yon side: `check_rejection`, `handler`, `server`,
  `storage`, `yon_doctor` and `yon_fuzzing`.
- `crates/tachyon-core` keeps `joined` (the doctor report and the prepared
  discovery that need both sides), the `renamed_tests`, `tests/it` and the
  fixtures that `tests/it` reads. Its `lib.rs` re-exports the same
  public names as before, so `tachyon-cli` and every other user of
  `tachyon_core` does not change.

Rules:

- `kwyckr` never depends on `kyckr`, and `kyckr` never depends on `kwyckr`,
  as a normal, build or dev dependency. Of the Tachyon and DYCKR crates, both
  use only the DYCKR crates (`dyckr`, `dyckr-source`, `dyckr-serve`) and the
  shared workspace crates (such as `tachyon-contracts`).
  Code that needs both sides goes into `tachyon-core`'s `joined` module.
  `cargo tree -p kwyckr` and `cargo tree -p kyckr` show this.
- Test helpers that `joined` and `tests/it` use from the other crates are
  behind a `test-support` feature: each crate has
  `#[cfg(any(test, feature = "test-support"))] pub mod test_support`, whose
  modules mirror the crate's own module paths. Only `tachyon-core`'s
  dev-dependencies turn the feature on, so with the workspace's resolver 3 it
  never reaches a normal build, and no test helper ships in a release.
- The `fuzzing` and `storage-*` features of `tachyon-core` forward to the
  same features of `kwyckr` and `kyckr`.
- Every test keeps its name inside its crate. A test that moved only changes
  the crate it runs in (for example `tachyon-core tac_web::...` becomes
  `kwyckr tac_web::...`).

The older ADRs stay as written. Where they name a path under
`crates/tachyon-core/src/`, the file now lives under `crates/kwyckr/src/` or
`crates/kyckr/src/` with the same path below `src/`.

## Consequences

- A later step can move `kwyckr` into the KWYCKR repository and `kyckr` into
  the KYCKR repository without changing their code.
- A change on one side rebuilds and retests only that crate and
  `tachyon-core`, not the other side.
- `cargo test -p tachyon-core --lib` no longer runs the Tac and Yon unit
  tests. Scripts and CI steps that run a set of unit tests name the crate
  that holds them (`-p kwyckr` or `-p kyckr`).
- Some items that were `pub(crate)` are now `pub`, because `tachyon-core`
  re-exports them or its tests use them through `test_support`. They are not
  new public API of `tachyon_core`.
- Reverting the one commit that made the split brings `tachyon-core` back
  whole.
