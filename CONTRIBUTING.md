# Contributing to KWYCKR

Thank you for your help. This page tells you how to report a bug, how to make a
change and which checks to run.

## Report a Bug or Ask for a Feature

Open an [issue](https://github.com/d31ma/KWYCKR/issues/new/choose). For a bug,
give the version or commit, your operating system, and the smallest example
that shows the problem.

Do not open an issue for a security problem. Follow [SECURITY.md](SECURITY.md).

## Set Up

1. Install [rustup](https://rustup.rs/). `rust-toolchain.toml` selects Rust
   1.97.1 for you. Check it with `cargo --version`.
2. Install [cargo-nextest](https://nexte.st/) and
   [cargo-deny](https://embarkstudios.github.io/cargo-deny/).
3. Install Node.js 24.5 or newer and Python 3. The tests start real `node` and
   `python3` programs. On Windows, use Node.js 24.20.0 or newer, because older
   versions can stop with an error when a test ends.
4. Install [Bun](https://bun.sh/) 1.4.3 or newer, then run
   `bun install --frozen-lockfile`. Some tests need the TypeScript compiler
   that this installs.

If `cargo --version` shows another version, a different `cargo` comes first on
your `PATH`. Then start the commands with `rustup run 1.97.1`, for example
`rustup run 1.97.1 cargo build`.

Some checks need more tools. The browser checks need Playwright's browsers. The
macOS app checks need Xcode, a desktop session and the Accessibility
permission.

## Make a Change

1. Start from `develop`. It holds all finished work. `main` holds only
   releases.

   ```sh
   git fetch origin
   git switch --create fix/short-name origin/develop
   ```

   Use `feat/<name>` for a feature and `fix/<name>` for a fix.
2. Write a small test that fails. Then write the code that makes it pass. Also
   test wrong input and limits.
3. Update the documents in the same change when the behavior changes.
4. Run the checks below.
5. Open a pull request into `develop` and fill in the template. Paste the
   results of your checks. GitHub Actions runs the full test suite only for a
   release into `main`, so nobody sees a test result that you do not write
   down.

Keep one purpose per branch. Do not mix generated files with other changes. Do
not add empty crates or placeholder modules. Do not force push a branch after
someone has started to review it.

## Checks

While you work, run only the tests of the code you change. For example:

```sh
cargo nextest run --locked -p kwyckr-migrate
```

Before you open the pull request, run the full gate from the root of the
repository:

```sh
cargo fmt --check
cargo check --workspace --all-targets --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --all-targets --locked --no-tests=fail
cargo nextest run --workspace --all-targets --all-features --locked --no-tests=fail
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
cargo deny check advisories bans licenses sources
```

For a change to documents only, the first command and this one are enough. It
checks the links and the required documents:

```sh
cargo test --locked -p cohesion-scan --test repository_policy
```

Other checks run in a browser or in a native app.
[docs/testing/touch-x-run-y.md](docs/testing/touch-x-run-y.md) says which of
them to run for each file.

Test coverage must stay at 80% or more for lines, functions and regions.
[ADR 0012](docs/adr/0012-whole-workspace-coverage-ratchet.md) explains how it is measured.

## Read Before You Change

| If you change | Read first |
| --- | --- |
| Anything | [CONTEXT.md](CONTEXT.md) for the words the project uses, and [docs/architecture/OVERVIEW.md](docs/architecture/OVERVIEW.md) |
| How files become routes | [docs/PHASE_1_SPEC.md](docs/PHASE_1_SPEC.md) and [docs/PHASE_2_SPEC.md](docs/PHASE_2_SPEC.md) |
| Templates, components or incremental builds | [docs/PHASE_3_SPEC.md](docs/PHASE_3_SPEC.md) |
| Native apps | [docs/PHASE_4_SPEC.md](docs/PHASE_4_SPEC.md) |
| File access, child processes or other security limits | [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) |
| A claim about a platform | [docs/SUPPORT_TIERS.md](docs/SUPPORT_TIERS.md) |

Decisions that are hard to undo are written down in [docs/adr/](docs/adr/). Add
a new one when you make such a decision.

## Code Style

Write code that a new graduate who reads English as a second language
understands on the first read.

- Use plain, common English words in names. Do not shorten them.
- Keep functions short. Return early instead of nesting deeply.
- Choose the simple construct over the clever one.
- Write no comments. Names and structure explain the code. Keep only the
  comments that a tool reads.
- Do not declare variables or constants at file level. Put them in a class or a
  type.

[docs/ENGINEERING_STANDARDS.md](docs/ENGINEERING_STANDARDS.md) has the full
rules.

## License of Your Work

The project uses the [MIT License](LICENSE). Your contribution is published
under the same license.
