# KWYCKR Rust Release Engineering

## Release Boundary

Engineering phases 0–7 implement:

- the compiler;
- the supervised server boundary;
- view semantics and islands;
- five native host families;
- migration tooling;
- automation for enterprise qualification.

`VERSION` records the product release identity. The internal Cargo package
identity stays `0.0.0-phase4`. This way, nobody can mistake package metadata
for the public product version.

Stable KWYCKR releases keep the existing product identity, which uses UTC
CalVer (calendar versioning). Internal Rust package versions are
implementation metadata. They do not replace the product version in `VERSION`
and in the artifact manifest. The build embeds `VERSION` at compile time in
`kwyckr --version` and in native artifact manifests. So when the release identity
changes, the executable cannot keep reporting the internal Cargo version.
`kwyckr --version` also prints the commit of the build after the version, such
as `26.12.03.07 (23453c221aa5)`. A build outside a git repository prints only
the version. A script that needs the version reads the first word.

The version form is `YY.MM.WW.DD`, taken from the UTC release date: the
two-digit year, the month, the week of the month and the ISO weekday
(Monday is `01`). Weeks start on Monday, and week `01` is the week that holds
the 1st, so a month can have a week `06`. For example, 2026-12-20 is
`26.12.03.07`. `VERSION`, the tag (`v26.12.03.07`), the release branch and
`website/client/manifest.json` use this four-part form. `package.json` and
`website/package.json` use the three-part form of the same date,
`YY.MM.WWDD` (`26.12.307`), because npm takes only three numbers. A second
release on the same day adds `-1`, `-2` to both forms. Old tags keep the old
form `YY.WW.DD` (ISO week), for example `v26.46.02`, and stay readable.

Versions are ordered by date, never by number: in 2026 a new version such as
`26.12.03.07` is a smaller number than an old one such as `26.46.02`.
`scripts/release/release-version.mjs` is the one rule that reads, checks,
converts and compares both forms. It is an unchanged copy of the YCKR file;
its test checks the copy's SHA-256. The publish workflow checks `VERSION`
with it, compares the package files with the three-part form, and checks that
the changelog heading's date gives the version. The site deploy workflow
accepts the new form and the old form.

## Branch Model

- The Rust cutover is complete. `develop` is the integration branch, and
  `main` is the release branch.
- Feature and fix branches use `feat/*` or `fix/*` and start from
  `origin/develop`. After their local gates pass, they are fast-forwarded into
  `develop`.
- A release reaches `main` through a pull request from `develop`. That pull
  request is the only time GitHub Actions runs the full CI.
- Release branches use `release/<YY.MM.WW.DD>` (UTC date). Create them from the updated
  remote default branch after the implementation is merged. Keep them forever.
- Keep old rewrite branches and local-recovery branches for comparison. Do
  not replace all of main with a recovered source tree.
- Never force-push release history. Never move an existing version tag.

## Release Inputs

Every release comes from:

- an immutable commit and an annotated tag;
- the exact `VERSION`;
- the committed `Cargo.lock`;
- the exact `rust-toolchain.toml`;
- pinned GitHub Actions;
- canonical contract versions;
- clean, temporary native builders;
- an explicit `SOURCE_DATE_EPOCH`.

## Required Artifacts

Each target archive contains:

- `kwyckr` or `kwyckr.exe`;
- license and third-party notices;
- installation notes;
- `manifest.json`;
- contract compatibility metadata.

The release contains:

- SHA-256 checksums that fail closed (any mismatch counts as a failure): a
  `.sha256` file beside each program, and `SHA256SUMS` for every file;
- a CycloneDX SBOM (software bill of materials);
- signed build provenance;
- keyless Sigstore signatures bound to the release workflow;
- release notes for people to read.

## Release CI

The Rust release workflow runs in CI (continuous integration). A tag starts
it, and it never creates its own tag. It:

1. verifies the tag, `VERSION`, the changelog, and the commit state;
2. runs all CI and compatibility gates;
3. builds on native runners for each target;
4. runs the produced binary on each runner;
5. packages deterministic target archives;
6. runs the [lifecycle drill](#lifecycle-drill) on each Linux and macOS
   runner with the archive it just built: it installs the previous published
   release, upgrades to the new archive, and rolls back;
7. generates an SBOM, and checksums from the files it is about to upload:
   `scripts/release/program-checksums.mjs` writes the `.sha256` file of each
   program and stops when one of the six is missing, and `SHA256SUMS` covers
   every file;
8. creates an attestation for every published archive;
9. prepares a draft that is not public, from the tag that already exists;
10. downloads the prepared assets on Linux x64/arm64, macOS x64/arm64, and
    Windows x64/arm64;
11. verifies every checksum, GitHub provenance attestation, and Sigstore
    signature;
12. tests each raw binary, under the name `kwyckr` that the installers give it,
    and the real installer, which fails closed. The
    tests cover schema contracts, the native companion ABI (application
    binary interface), client plans, and production start. The downloaded
    Linux binary also runs the browser/storage and website typing gates
    against the runtime that it emitted;
13. makes the release public only after every verification succeeds.

Without `KWYCKR_BASE_URL`, both installers download from
`https://github.com/d31ma/KWYCKR/releases/latest/download`. GitHub sends that
address to the release that step 13 marks as the latest, so no file holds a
version that a release must change. `bun run test:installers` checks, without
the network, that this release has every file that the installers ask for.

The workflow never creates or moves a tag. It never overwrites a release
asset. If a verification fails, the draft stays non-public so that people can
investigate.

### Website

The Linux x64 verification job also bundles the website with the downloaded
binary (`cd website && bun run bundle`) and packages `website/dist/web` as a
deterministic `kwyckr-site-<version>.zip` (named by
`SITE_ASSET_PREFIX` in `publish.yml` and `site-deploy.yml`) with a `site-version.json` inside.
This step may fail without blocking the binary release. After the release is
public, the `site-release` job attests the zip and attaches it and its
`.sha256` to the release. It never replaces an existing asset.

The site's Run buttons show the recorded runs in `website/runs/`, and the
bundle publishes only those. So before the release branch is cut, record the
examples on the release commit (`TAC_SNIPPETS_RECORD=1 bun run
verify:snippets`, with every server toolchain and Redis) and commit the
recordings to `develop`, replacing the contents of `website/runs/`. A
recording whose example files changed since it was recorded is left out of the
site (see "Recorded runs" in `website/README.md`).

Staging runs on K3s and is reachable only on a private network. Its pull
deployer deploys the
release's zip there, probes it, and sets the commit status `site-staging/k3s`
on the release commit, with the description
`<version> <first 12 hex of the zip SHA-256>`.

A release does not deploy the website. A maintainer starts the deployment by
hand after the release is public:

```sh
gh workflow run site-deploy.yml -f version=<version>
```

`site-deploy.yml` then checks the zip's
SHA-256 and waits up to 20 minutes for that status to be `success` for exactly
this zip. It stops at once on `failure` or `error`. It then deploys the same zip
to Amplify `production` (`tachyon.del.ma`) and probes it. If the production
probes fail, it redeploys the version production served before and fails the
run. To roll back or redeploy without waiting for staging, run:

```sh
gh workflow run site-deploy.yml -f version=<version> -f target=production
```

The deploy job runs in GitHub environment `site-production` (limited to `main`)
and assumes `tachyon-site-deploy-production` through OIDC. It reads the commit
status with its own token (`statuses: read`). The role, the Amplify app and its
headers are defined in d31ma/PaaS (`infra/tachyon/amplify`,
`docs/runbooks/site-deploy.md`). App id, role and probes are in
`.github/site-deploy.json`. `scripts/site-deploy.mjs` does the packaging, the
staging wait, the deployment and the probes; `bun run test:site-deploy` tests it.

### Dry Run

Before a release PR, run the workflow's dry run on the branch you mean to
release, so the native artifact jobs and the release checks run on GitHub's
runners with the toolchains the workflow installs:

```sh
gh workflow run publish.yml --ref <branch> -f dry_run=true
```

A dry run takes no tag. It builds all six native artifacts and runs the
lifecycle drill on the Linux and macOS ones. It then runs every check of the
staged-release verification on those artifacts, with checksums made from them.
It skips the full qualification suite, the SBOM, every attestation and Sigstore
step, and it never creates, edits or downloads a release.

Cross-building may add to the matrix. It never replaces native evidence for
promotion.

Release qualification always runs on GitHub-hosted runners. `rust-ci.yml`
chooses a self-hosted runner only for pushes to branches when
`TACHYON_SELF_HOSTED` is `true`, and a release tag is not a branch.
[SELF_HOSTED_RUNNERS.md](SELF_HOSTED_RUNNERS.md) describes the self-hosted
runners that maintainers can use for branch CI.

[RECONCILIATION.md](RECONCILIATION.md) lists the local features being
reconciled. Its acceptance gates must pass on the actual downloaded draft
assets, not only on a local developer executable. The existing `v26.35.07`
assets never change. The restored features and the input-focus fix need a new
qualified version.

## Failure Policy

If the gate for one platform fails, downgrade or leave out that platform. Do
not label it wrongly and do not disable the gate. Security fixes for healthy
targets do not have to wait for an unrelated preview platform. However, the
release notes must state the exact reduced matrix.

Never skip a contract, security, upgrade, rollback, packaging, or native
execution test only to keep the release matrix green.

## Rollback

Before a release can be supported:

- installer changes have an uninstall and rollback plan;
- every persistent format has fixtures for forward and backward
  compatibility;
- irreversible migrations are explicit and require a verified backup;
- the previous supported binary can be reinstalled from kept artifacts;
- users can see the rollback limitations before an upgrade begins.

## Lifecycle Drill

`scripts/release/lifecycle-drill.sh` proves that users can upgrade from the
previous release and roll back to it. It runs on macOS and Linux:

1. It downloads the previous release's archive for this machine. It checks the
   archive against the release `SHA256SUMS`, then checks every file inside it.
2. It checks the candidate archive the same way. It also checks that a
   modified binary fails verification, and that the candidate binary is not
   the previous release's binary.
3. It installs the previous `kwyckr` and scaffolds a sample app with it. The
   app has a Server controller that serves `server/data/notes.json`, a `.env`
   file with one secret, and a git commit of its source.
4. It bundles and starts the app with the previous `kwyckr`, checks that the app
   serves the stored data, and stops it with SIGTERM. Then it records the
   SHA-256 of every project file outside `dist/` and `.git/`.
5. It upgrades the binary in place, using the same staged rename as
   `install.sh`, and checks that the upgrade changed no project file.
6. It migrates the app the way a user would: `yckr --kw migrate check`, then
   `yckr --kw migrate fix --write`, with no manual edits. After the fix, the app
   has its controller in `server/controllers/`, no `server/routes/` folder, and
   only `view.html` in `client/pages/`. Then it bundles and serves the app with
   the cache and `dist/` that the previous release left.
7. It rolls back by downloading the previous archive again and installing its
   binary. It reverts the migration's source changes with `git checkout` and
   `git clean`. Then it bundles and serves the app with the cache and `dist/`
   that the candidate left.
8. It uninstalls and checks that nothing is left behind.

Release `26.46.02` has no `kwyckr-*` archives. Only when the previous release is
exactly `26.46.02`, the drill skips the steps that need it: 1, 3, 4, 5, 6 and 7.
It prints a line that starts with `SKIPPED:`. It still checks the candidate
archive, installs the candidate, bundles and serves the sample app with it, and
uninstalls it. No other version is skipped: when the archive of another release
is missing, the drill fails.

Every installed binary must match its archive byte for byte. The data and
config files (`server/data/notes.json`, `.env` and `package.json`) must be
unchanged after the migration and after each run. After the rollback, every
project file must match what the previous release had.

The drill marks each step with `=== <step> <UTC time>` and
`=== <step> rc=<code>`. It writes `lifecycle-drill.log`, one
`start-<run>-backend.log` and one `start-<run>.log` for each run of the app,
`project.sums` and `kept.sums` to `--log-dir`. By
default that is `$LOG_ROOT/KWYCKR/lifecycle-drill-<UTC time>`. Without
`$LOG_ROOT`, it uses the runner's or the system's temp folder.

Run it in these three places:

- **Before the release PR:** the release session runs it on the release tip.
  First it builds the candidate with `scripts/release/build-artifact.sh`.

  ```sh
  CARGO_TARGET_DIR=<build folder> scripts/release/build-artifact.sh <out>
  scripts/release/lifecycle-drill.sh --from <previous version> --candidate <out>/kwyckr-<version>-<arch>-<os>.tar.gz
  ```

- **In `rust-ci.yml`:** the `release-lifecycle` job runs it with no
  arguments. Then the drill builds the candidate twice and checks that the
  two archives are identical.
- **In `publish.yml`:** each Linux and macOS build job runs it on the archive
  it just built, before `stage-release` creates the draft. If a drill fails,
  no draft is created. The job keeps the drill logs as the
  `lifecycle-drill-<asset>` artifact.

Each run starts the app as two production processes that share one new key file:
`yckr --k serve --production --key-file <file>`, then
`yckr --kw start --backend <url> --key-file <file>`. The launcher runs the
installed `kwyckr` through `--kw-path`, so it downloads nothing.

`yckr --k serve --production` refuses to run handlers on a host that cannot
confine their egress (KY2113, ADR 0113), such as Linux without Landlock. When
that happens, the drill logs the refusal and starts the backend again with
`--egress-floor proxy` and the profile `server/application.drill.json`, which sets
`egress.enforcement` to `proxy`. It removes that file after the run. Each run logs
which enforcement it used.

`--from` defaults to `TAC_DRILL_FROM`, or else to the latest published release.
Its tag must be a version that `scripts/release/release-version.mjs` accepts, such
as `v26.12.05.01`.
The drill needs `node` 24.5 or later on `PATH` for the sample app's route, and
`bun`, because `yckr --k serve --production` runs the sample app's JavaScript
with Bun (KY2112 when it is missing). Every job that runs the drill installs
both at the pinned versions. The drill also needs `git` to revert the
migration. `TAC_DRILL_RELEASE_URL` replaces the download folder of the `--from`
release.

The drill does not cover Windows; `install.ps1` has its own backup and restore
test in `publish.yml`.

The step "Verify features in the downloaded executable" in `publish.yml` also
starts the KYCKR engine in production. Windows cannot confine handler egress, so
the step passes `--egress-floor proxy` to `scripts/release/feature-smoke.mjs`
there, and `os` on the other systems. The script writes the same value into
`egress.enforcement` of its sample project. The engine needs both.

### Rolling Back an Install

To put back a previous release, run the installer with that release's download
folder:

```sh
curl -fsSL https://github.com/d31ma/KWYCKR/releases/download/v<version>/install.sh \
  | KWYCKR_BASE_URL=https://github.com/d31ma/KWYCKR/releases/download/v<version> sh
```

A release from before the rename reads another setting. Follow the install
steps in the guide of that release.

Rolling back the binary does not roll back source changes. If you ran
`yckr --kw migrate fix --write` after the upgrade, revert those source changes,
for example with `git checkout`, before you run the older program.
