# B2 release pipeline: kwyckr only

Base: 5efb50e9d. Edited copies are in `b2/new/`, the unchanged originals in `b2/orig/`.
Full workflow diff: `b2/publish.diff`. Nothing was built or run; only `bash -n`, `sh -n`
and a YAML parse were checked.

## Files changed (in b2/new)

- `.github/workflows/publish.yml`
- `scripts/release/build-artifact.sh` (keep git mode 100755)
- `scripts/release/lifecycle-drill.sh` (keep git mode 100755)
- `install.sh` (git mode 100644)
- `install.ps1`
- `scripts/ci/build-lua-runtime.mjs`

Read and left unchanged (they already use kwyckr through ProductBinaries):
`scripts/release/feature-smoke.mjs` (kwyckr from KWYCKR_BIN, kyckr from
`ProductBinaries.presentKyckr()`), `scripts/release/server-probe.mjs`,
`scripts/release/server-probe-test.mjs`, `scripts/schema-contract-smoke.mjs`
(`ProductBinaries.wholeApp('release')`), `scripts/native/companion-test.mjs`,
`scripts/storage-browser-test.mjs`, `scripts/runtime-browser-test.mjs`,
`scripts/website-browser-test.mjs` (all `ProductBinaries.kwyckr(...)`),
`scripts/run-site.mjs` (bundle uses `ProductBinaries.kwyckr`).

## Changed steps (file:line before -> now)

### .github/workflows/publish.yml

- 119-152 build matrix: `asset: ty-<platform>[.exe]`, `binary: ty[.exe]`,
  `kwyckr_asset`, `kyckr_asset` -> `asset: kwyckr-<platform>[.exe]`,
  `binary: kwyckr[.exe]`; the two extra asset keys are gone.
- 189-196 "Build a deterministic auditable archive": unchanged text; it now
  builds kwyckr through build-artifact.sh.
- 206-223 "Build the kwyckr and kyckr executables and put them in release/ beside ty":
  removed (build-artifact.sh builds kwyckr; kyckr is no longer built here).
- 225-237 version check: loop over three assets -> one check of `${ASSET}`.
- 245 Bun step name "... the sample app's ty start requires" ->
  "... the sample app's whole-app start requires".
- new before the drill (Unix runners only): "Install the kyckr engine from KYCKR at
  the commit pinned in scripts/product-binaries.mjs" (`node scripts/ci/install-kyckr.mjs`)
  and "Install the yckr launcher pinned in Cargo.lock"
  (`ProductBinaries.installLauncher()`), the same two steps rust-ci.yml uses.
- 256 drill: `find ... -name 'tachyon-*.tar.gz'` -> `'kwyckr-*.tar.gz'`.
- 314 SBOM bundle `release/tachyon-<version>-sbom.cdx.tar.gz` ->
  `release/kwyckr-<version>-sbom.cdx.tar.gz`.
- 425-457 verify-release matrix: same renames as the build matrix; `kwyckr_asset`
  and `kyckr_asset` removed.
- 567-581 "Name a byte-identical copy of the downloaded executable ty" -> copies the
  asset to `$RUNNER_TEMP/kwyckr-bin/kwyckr[.exe]` and writes
  `KWYCKR_BIN=...` to `$GITHUB_ENV` (was `TAC_BIN=.../ty-bin/ty`).
- 583-605 "Name byte-identical copies of the downloaded kwyckr and kyckr executables"
  (step id product-binaries): removed.
- new before "Verify features": "Install OpenSSL build dependencies for the kyckr
  engine" (Linux, copied from the build job), "Put the Visual Studio clang on PATH
  for the kyckr engine on Windows ARM64" (copied from the build job), then the
  install-kyckr and installLauncher steps (all six runners). feature-smoke needs
  kyckr; schema-contract-smoke needs kyckr and the yckr launcher.
- 609-611 "Verify features" env `KWYCKR_BIN`/`KYCKR_BIN` from step outputs: removed;
  KWYCKR_BIN now comes from `$GITHUB_ENV`, kyckr from the machine config that
  install-kyckr.mjs writes.
- 731 `node scripts/ci/build-lua-runtime.mjs "${TAC_BIN}"` -> `"${KWYCKR_BIN}"`.
- 749 `"${TAC_BIN}" build website ...` -> `"${KWYCKR_BIN}" build website ...`.
- 762 `(cd website && TAC_BIN="${TAC_BIN}" bun run bundle)` ->
  `(cd website && bun run bundle)` (run-site.mjs takes kwyckr from KWYCKR_BIN).
- 810 Unix clean install: `installed="${TAC_INSTALL_DIR}/ty"` -> `.../kwyckr`.
- 875, 890 Windows clean install: `ty.exe` -> `kwyckr.exe`.
- site-release job: no change needed (it only moves the zip; the zip is built in
  verify-release, see 762).

### scripts/release/build-artifact.sh

- 42 `build --release --locked -p tachyon-cli --bin ty --features shipped` ->
  `build --release --locked -p kwyckr-cli --bin kwyckr` (`--target` and
  `cargo auditable` with TAC_AUDITABLE=1 unchanged).
- 71 INSTALL.md heading `# Tachyon <version>` -> `# KWYCKR <version>`.
- 163 archive `tachyon-<version>-<arch>-<os>` -> `kwyckr-<version>-<arch>-<os>`.
- 165-167 binary `ty`/`ty.exe` -> `kwyckr`/`kwyckr.exe`.
- 170 progress line "building ty" -> "building kwyckr".

### scripts/release/lifecycle-drill.sh

- 11-14 usage: adds that the archives hold kwyckr and the sample app runs as the
  whole app (yckr launcher + installed kwyckr + kyckr from install-kyckr.mjs).
- 18 usage archive name -> `kwyckr-<version>-<arch>-<os>.tar.gz`.
- 22, 450 default log folder `$LOG_ROOT/TACHYON/...` -> `$LOG_ROOT/KWYCKR/...`.
- 117 previous archive name -> `kwyckr-<version>-...`.
- 140, 142, 157-158 `tachyon-*` -> `kwyckr-*`.
- 163-206, 339, 371, 386, 396-397 every `bin/ty` -> `bin/kwyckr`;
  189 `.ty.download.` -> `.kwyckr.download.`.
- 212 `ty init` -> `kwyckr init`; 237-244 `ty migrate check|fix` -> `kwyckr migrate ...`
  (messages too).
- 276 `ty bundle` -> `kwyckr bundle`.
- new function `whole_app_command` (after stop_server): asks
  `ProductBinaries.wholeApp('release')` with `KWYCKR_BIN=<prefix>/bin/kwyckr` for the
  launcher, its YCKR_CACHE_DIR and `wholeAppArguments('start', project, ['--port', port])`.
- 288 `ty start <project> --port <port>` -> the whole app started from that command
  (`YCKR_CACHE_DIR=... yckr --kw --k --kw-version ... --k-version ... start <project> --port <port>`).
- 297, 303, 308, 319 messages "ty start" -> "the whole app".
- 412 temp folder `ty-lifecycle-` -> `kwyckr-lifecycle-`.

### install.sh / install.ps1

- install.sh 37, 95-96, 112, 117, 127, 130: asset `ty-<os>-<arch>` ->
  `kwyckr-<os>-<arch>`, installs `$dest/kwyckr` through `.kwyckr.download.XXXXXX`,
  messages name kwyckr.
- install.ps1 19, 60, 117-119, 129, 137, 140: asset `kwyckr-windows-<arch>.exe`,
  installs `kwyckr.exe`, temp names `kwyckr-<guid>.download|backup`, messages.

### scripts/ci/build-lua-runtime.mjs

- 7 usage `<ty>` -> `<kwyckr>`; 23 temp prefix `ty-lua-runtime-` -> `kwyckr-lua-runtime-`.

## Names that stay in the changed files, and why

- `TAC_AUDITABLE`, `TAC_RELEASE_TARGET` (build-artifact.sh, publish.yml),
  `TAC_DRILL_FROM`, `TAC_DRILL_RELEASE_URL`, `TAC_CACHE_DIR` (drill),
  `TAC_BASE_URL`, `TAC_INSTALL_DIR` (installers, publish.yml), `TAC_WEBSITE_OUTPUT`,
  `TAC_SWIFT_WASM_*`, `TAC_BROWSER_REQUIRE_TOOLCHAINS`: existing variables; the rule
  is no new variables and no renames.
- `TAC_BIN`: no longer in any changed file. `scripts/product-binaries.mjs` still
  reads it as a deprecated fallback (not my file).
- `tachyon` in publish.yml: cache keys and paths (`~/.cache/tachyon/...`,
  `tachyon-ruby-web-`, `tachyon-lua-web-`), temp folders (`tachyon-toolchains`,
  `tachyon-emscripten`, `tachyon-website`, `tachyon-bin`, `tachyon-release-http.log`):
  internal names, kept so caches stay valid; renaming is optional.
- publish.yml stage-release `--title "Tachyon ${VERSION}"`: kept (brand); see Q6.
- install.sh/ps1 `TACHYON` banner, `tachyon_progress`, `Write-TachyonStep` and the
  other `Tachyon*` function names, the Windows default folder `%LOCALAPPDATA%\Tachyon`:
  kept (brand, and the policy test names some of them).
- build-artifact.sh `https://tachyon.del.ma/docs/installation`: the real docs site.
- drill `YON_EGRESS_ENFORCEMENT`, `KY2113`: backend names, still correct (kyckr prints them).
- `ty` names: none left in the changed files.

## Other files that must change with this (not mine; others edit them)

- `tools/cohesion-scan/tests/repository_policy.rs`:
  - 176-190 `a_local_gate_builds_the_release_binary_with_the_shipped_features`
    expects `build --release --locked -p tachyon-cli --bin ty --features shipped`
    in build-artifact.sh, package.json and rust-ci.yml -> must expect
    `build --release --locked -p kwyckr-cli --bin kwyckr`.
  - 762-765 `stable_release_is_tag_gated_and_fail_closed` expects
    `mktemp "${dest}/.ty.download.XXXXXX"` and `mv "$tmp" "$dest/ty"` in install.sh
    -> `.kwyckr.download.XXXXXX` and `$dest/kwyckr`.
  - 811 message "... the sample app's ty start requires" (text only).
  - 955 `the_snippet_job_builds_ty_with_the_shipped_feature_set` expects
    `--bin ty --features shipped` in build-artifact.sh -> remove or change.
  - 964 reads `crates/tachyon-cli/Cargo.toml` (deleted by B2).
- `package.json` 15 `test:release-build` -> `cargo build --release --locked -p kwyckr-cli --bin kwyckr`.
- `.github/workflows/rust-ci.yml` release-lifecycle job (about 1700-1735): runs
  `./scripts/release/lifecycle-drill.sh`; it now needs the install-kyckr and
  installLauncher steps before the drill. 477 and 875 call build-lua-runtime.mjs
  with `target/*/ty`.
- Docs: `docs/RELEASE_ENGINEERING.md` 81, 200-254 (archive name, log folder
  `$LOG_ROOT/TACHYON` -> `KWYCKR`), `docs/CUTOVER.md` 52, 266, `README.md` 127-136,
  install docs on the website (they install `ty`).

## Open questions

1. No previous kwyckr archive exists. The drill installs the previous published
   release from `kwyckr-<from>-<arch>-<os>.tar.gz`, and by default `<from>` is the
   latest release (v26.46.02, which ships `tachyon-*.tar.gz` with `bin/ty`). So the
   drill (publish.yml build job and rust-ci.yml release-lifecycle) fails until one
   kwyckr-only release is published. Upgrading from `ty` to `kwyckr` is not the same
   binary, and the hub forbids aliases. What should the first kwyckr release do:
   skip the drill once, or run a candidate-only drill (no previous, no rollback)?
2. The drill's whole-app start is not proven. Unverified: that
   `yckr --kw --k start <project> --port <port>` passes `--port` to the frontend; that
   `/` answers with the Yon controller's JSON (the drill expects `notes.json`), not
   the page from `client/pages`; and that `kwyckr init` creates `server/data` and
   `server/routes` (the drill writes into them). The previous version of this check
   ran one `ty start`.
3. The backend used in release checks is kyckr built from source at
   `ProductBinaries.backendRevision`, not a KYCKR release binary. Is that the backend
   the release should be verified against?
4. `install.sh` and `install.ps1` default to `.../releases/download/v26.46.02`, which
   has no `kwyckr-<os>-<arch>` asset. Who moves that pin to the first kwyckr-only release?
5. Users who installed `ty` keep it; the installer now writes a second file
   `kwyckr` and never removes `ty`. Is a release note enough?
6. The release title stays "Tachyon <version>", the INSTALL.md heading in the archive
   is now "KWYCKR <version>". Keep both, or one name everywhere?

## Risks

- Time: verify-release now builds kyckr and the yckr launcher from source with cargo on
  all six runners. Its timeout is 25 minutes except linux-x64 (90). macOS and Windows
  may need a longer timeout. The build job (75 minutes) now also builds both before
  the drill on the four Unix runners.
- Windows ARM64: kyckr needs clang there; I copied the build job's clang step. Linux:
  I copied the OpenSSL step. Both are guesses that kyckr needs the same as before.
- The drill does not drop YCKR_RELEASE_BASE from the launcher's environment
  (`ProductBinaries.launcherEnvironment` does); harmless unless a runner sets it.
