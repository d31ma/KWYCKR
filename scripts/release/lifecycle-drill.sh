#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RELEASES_URL="https://github.com/d31ma/KWYCKR/releases"
RELEASE_WITHOUT_KWYCKR_ARCHIVES="26.46.02"

usage() {
  cat <<EOF
Usage: scripts/release/lifecycle-drill.sh [--from VERSION] [--candidate ARCHIVE] [--log-dir DIR]

Installs the published release VERSION from its release archive, runs a sample
app, upgrades to the candidate build and migrates the app, checks the app's data
and config survive, rolls back to VERSION from its archive with the source
reverted, and uninstalls. The archives hold kwyckr. The sample app runs as the
whole app: the yckr launcher pinned in Cargo.lock starts the installed kwyckr
with the kyckr backend that node scripts/ci/install-kyckr.mjs installs.

  --from VERSION       Published release to start from and roll back to.
                       Defaults to DRILL_FROM, else the latest published release.
  --candidate ARCHIVE  Candidate release archive (kwyckr-<version>-<arch>-<os>.tar.gz).
                       Without it, scripts/release/build-artifact.sh builds the
                       candidate twice from this checkout and checks it is reproducible.
  --log-dir DIR        Where the drill log and server logs go.
                       Defaults to \$LOG_ROOT/KWYCKR/lifecycle-drill-<UTC time>.

DRILL_RELEASE_URL overrides the download folder of the --from release.

Release ${RELEASE_WITHOUT_KWYCKR_ARCHIVES} has no kwyckr archives. Only when VERSION is ${RELEASE_WITHOUT_KWYCKR_ARCHIVES}, the drill
prints SKIPPED, leaves out the upgrade and the rollback, and still checks,
installs, runs and uninstalls the candidate.
EOF
}

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

stamp() {
  date -u +%Y-%m-%dT%H:%M:%SZ
}

run_step() {
  local name=$1
  shift
  echo "=== ${name} $(stamp)"
  local rc=0
  set +e
  (
    set -euo pipefail
    "$@"
  )
  rc=$?
  set -e
  echo "=== ${name} rc=${rc} $(stamp)"
  [ "${rc}" -eq 0 ] || exit "${rc}"
}

checksum() {
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

verify_checksums() {
  if command -v sha256sum > /dev/null 2>&1; then
    (cd "$1" && sha256sum --quiet --check SHA256SUMS)
  else
    (cd "$1" && shasum -a 256 --quiet --check SHA256SUMS)
  fi
}

platform_os() {
  case "$(uname -s)" in
    Darwin) echo macos ;;
    Linux) echo linux ;;
    *) fail "the drill runs on macOS or Linux; Windows rollback is covered by install.ps1" ;;
  esac
}

platform_arch() {
  case "$(uname -m)" in
    arm64 | aarch64) echo aarch64 ;;
    *) echo x86_64 ;;
  esac
}

latest_release() {
  local location
  location="$(curl -fsSI --retry 12 --retry-delay 15 --retry-all-errors --connect-timeout 15 "${RELEASES_URL}/latest" | tr -d '\r' | awk 'tolower($1) == "location:" { print $2 }' | tail -1)"
  [ -n "${location}" ] || fail "could not find the latest published release"
  local version
  version="$(basename "${location}" | sed 's/^v//')"
  node "${REPO_ROOT}/scripts/release/release-version.mjs" check "${version}" > /dev/null || fail "the latest published release is '${version}', not a version"
  echo "${version}"
}

free_port() {
  node -e 'const server = require("node:net").createServer(); server.listen(0, "127.0.0.1", () => { console.log(server.address().port); server.close() })'
}

fingerprint() {
  local project=$1
  (cd "${project}" && find . \( -path ./dist -o -path ./.git -o -path ./node_modules \) -prune -o -type f -print | LC_ALL=C sort | while IFS= read -r file; do
    printf '%s  %s\n' "$(checksum "${file}")" "${file}"
  done)
}

kept_fingerprint() {
  local project=$1
  (cd "${project}" && for file in server/data/notes.json .env package.json; do
    printf '%s  %s\n' "$(checksum "${file}")" "${file}"
  done)
}

fetch_previous() {
  local version=$1
  local work=$2
  local base="${DRILL_RELEASE_URL:-${RELEASES_URL}/download/v${version}}"
  local name
  name="kwyckr-${version}-$(platform_arch)-$(platform_os)"
  echo "    fetching ${base}/${name}.tar.gz"
  mkdir -p "${work}/download" "${work}/previous"
  curl -fsSL --retry 12 --retry-delay 15 --retry-all-errors --connect-timeout 15 "${base}/${name}.tar.gz" -o "${work}/download/${name}.tar.gz"
  curl -fsSL --retry 12 --retry-delay 15 --retry-all-errors --connect-timeout 15 "${base}/SHA256SUMS" -o "${work}/download/SHA256SUMS"
  local expected
  expected="$(awk -v asset="${name}.tar.gz" '$2 == asset { print $1; exit }' "${work}/download/SHA256SUMS")"
  [ -n "${expected}" ] || fail "release ${version} publishes no checksum for ${name}.tar.gz"
  [ "$(checksum "${work}/download/${name}.tar.gz")" = "${expected}" ] \
    || fail "the ${version} archive does not match the release SHA256SUMS"
  echo "    ok   the ${version} archive matches the release SHA256SUMS"
  tar -xzf "${work}/download/${name}.tar.gz" -C "${work}/previous"
  verify_checksums "${work}/previous/${name}" || fail "the ${version} archive contents do not match its SHA256SUMS"
  echo "    ok   every file in the ${version} archive matches its SHA256SUMS"
  ln -s "${name}" "${work}/previous/artifact"
}

build_candidate() {
  local work=$1
  echo "    building the candidate twice from ${REPO_ROOT}"
  "${REPO_ROOT}/scripts/release/build-artifact.sh" "${work}/build-a"
  "${REPO_ROOT}/scripts/release/build-artifact.sh" "${work}/build-b"
  local first
  first="$(find "${work}/build-a" -maxdepth 1 -type f -name 'kwyckr-*.tar.gz' | head -1)"
  local second
  second="$(find "${work}/build-b" -maxdepth 1 -type f -name 'kwyckr-*.tar.gz' | head -1)"
  [ -n "${first}" ] && [ -n "${second}" ] || fail "the candidate archive was not produced"
  [ "$(checksum "${first}")" = "$(checksum "${second}")" ] \
    || fail "two builds of one commit produced different release archives"
  echo "    ok   the candidate archive is bit-identical across two packagings"
  cp "${first}" "${work}/candidate.tar.gz"
}

unpack_candidate() {
  local archive=$1
  local work=$2
  [ -f "${archive}" ] || fail "no candidate archive at ${archive}"
  mkdir -p "${work}/candidate"
  tar -xzf "${archive}" -C "${work}/candidate"
  local unpacked
  unpacked="$(find "${work}/candidate" -mindepth 1 -maxdepth 1 -type d -name 'kwyckr-*' | head -1)"
  [ -n "${unpacked}" ] || fail "the candidate archive holds no kwyckr-* folder"
  ln -s "$(basename "${unpacked}")" "${work}/candidate/artifact"
  verify_checksums "${work}/candidate/artifact" || fail "the candidate archive contents do not match its SHA256SUMS"
  echo "    ok   every file in the candidate archive matches its SHA256SUMS"
  cp -R "${unpacked}" "${work}/tampered"
  printf '\0' >> "${work}/tampered/bin/kwyckr"
  if verify_checksums "${work}/tampered" > /dev/null 2>&1; then
    fail "a modified candidate binary passed checksum verification"
  fi
  echo "    ok   a modified candidate fails verification"
  echo "    candidate manifest:"
  sed 's/^/      /' "${work}/candidate/artifact/manifest.json"
}

check_candidate_is_new() {
  local work=$1
  local previous_version=$2
  local candidate_version
  candidate_version="$(node -p 'require(process.argv[1]).release_version' "${work}/candidate/artifact/manifest.json")"
  if [ -e "${work}/from-latest" ] && [ "${candidate_version}" = "${previous_version}" ]; then
    fail "the latest published release is already ${candidate_version}; pass --from with the release before it"
  fi
}

step_verify_candidate() {
  local archive=$1
  local work=$2
  unpack_candidate "${archive}" "${work}"
  local previous_sum
  previous_sum="$(checksum "${work}/previous/artifact/bin/kwyckr")"
  [ "$(checksum "${work}/candidate/artifact/bin/kwyckr")" != "${previous_sum}" ] \
    || fail "the candidate binary is the previous release's binary"
  echo "    ok   the candidate binary differs from the previous release"
  local previous_version
  previous_version="$(node -p 'require(process.argv[1]).release_version' "${work}/previous/artifact/manifest.json")"
  check_candidate_is_new "${work}" "${previous_version}"
}

step_verify_first_candidate() {
  local archive=$1
  local work=$2
  unpack_candidate "${archive}" "${work}"
  check_candidate_is_new "${work}" "${RELEASE_WITHOUT_KWYCKR_ARCHIVES}"
}

install_binary() {
  local source=$1
  local prefix=$2
  mkdir -p "${prefix}/bin"
  local staged
  staged="$(mktemp "${prefix}/bin/.kwyckr.download.XXXXXX")"
  cp "${source}" "${staged}"
  chmod 0755 "${staged}"
  mv "${staged}" "${prefix}/bin/kwyckr"
}

check_installed() {
  local artifact=$1
  local prefix=$2
  local expected_version
  expected_version="$(node -p 'require(process.argv[1]).release_version' "${artifact}/manifest.json")"
  local installed
  installed="$("${prefix}/bin/kwyckr" --version)" || fail "the installed binary does not run"
  [ "${installed%% *}" = "${expected_version}" ] \
    || fail "installed version '${installed}' does not match the archive manifest '${expected_version}'"
  [ "$(checksum "${prefix}/bin/kwyckr")" = "$(checksum "${artifact}/bin/kwyckr")" ] \
    || fail "the installed binary is not the archive's binary"
  echo "    ok   installed ${installed} ($(checksum "${prefix}/bin/kwyckr" | cut -c1-12))"
}

write_machine_settings() {
  local work=$1
  mkdir -p "${work}/home/.yckr"
  node -p 'JSON.stringify({ format: 1, cache: { dir: process.argv[1] } })' "${work}/cache" > "${work}/home/.yckr/config.json"
  SAMPLE_HOME="${work}/home"
}

write_sample_app() {
  local prefix=$1
  local project=$2
  HOME="${SAMPLE_HOME}" "${prefix}/bin/kwyckr" init "${project}" --name "Lifecycle Drill"
  printf '{"notes":["written before the upgrade"],"schema":1}\n' > "${project}/server/data/notes.json"
  printf 'DRILL_SECRET=kept\n' > "${project}/.env"
  cat > "${project}/server/controllers/HomeController.js" <<'EOF'
@RequestRoute("/")
@Public
export class HomeController {
  @GetRoute
  async get() {
    const { readFile } = await import('node:fs/promises')
    return JSON.parse(await readFile(new URL('../data/notes.json', import.meta.url), 'utf8'))
  }
}
EOF
}

commit_sample_app() {
  local project=$1
  git -C "${project}" init -q
  git -C "${project}" add -A
  git -C "${project}" -c user.name="Lifecycle Drill" -c user.email=drill@localhost commit -q -m "before the upgrade"
  echo "    committed $(git -C "${project}" ls-files | wc -l | tr -d ' ') tracked files as the pre-upgrade source"
}

migrate_sample_app() {
  local prefix=$1
  local project=$2
  HOME="${SAMPLE_HOME}" "${prefix}/bin/kwyckr" migrate check "${project}" || fail "the candidate's kwyckr migrate check failed"
  HOME="${SAMPLE_HOME}" "${prefix}/bin/kwyckr" migrate fix "${project}" --write || fail "the candidate's kwyckr migrate fix --write failed"
  [ ! -e "${project}/server/routes" ] || fail "kwyckr migrate fix --write left server/routes behind"
  [ -f "${project}/server/controllers/HomeController.js" ] || fail "kwyckr migrate fix --write lost the app's controller"
  [ "$(ls -A "${project}/client/pages")" = "view.html" ] || fail "kwyckr migrate fix --write left more than view.html in client/pages"
  echo "    ok   the candidate's kwyckr migrate check and fix --write keep the app in the current layout"
  git -C "${project}" status --short | sed 's/^/      /'
}

revert_sample_app() {
  local project=$1
  git -C "${project}" checkout -- .
  git -C "${project}" clean -fd -e dist
  echo "    reverted the migration's source changes with git checkout and git clean"
}

stop_server() {
  local server=$1
  kill -TERM "${server}" 2> /dev/null || return 0
  for _ in $(seq 1 30); do
    kill -0 "${server}" 2> /dev/null || return 0
    sleep 0.5
  done
  kill -KILL "${server}" 2> /dev/null || true
  return 1
}

product_binary() {
  node --input-type=module -e '
    const { ProductBinaries } = await import(process.argv[1])
    console.log(ProductBinaries[process.argv[2]]())
  ' "${REPO_ROOT}/scripts/product-binaries.mjs" "$1"
}

write_backend_key() {
  (umask 077 && node -e 'console.log(require("node:crypto").randomBytes(32).toString("base64url"))' > "$1")
}

show_server_log() {
  echo "    last lines of $1:" >&2
  tail -20 "$1" | sed 's/^/      /' >&2
}

await_backend() {
  local server=$1
  local log=$2
  for _ in $(seq 1 120); do
    ! grep -qs 'ready at' "${log}" || return 0
    kill -0 "${server}" 2> /dev/null || return 1
    sleep 0.5
  done
  return 1
}

await_answer() {
  local server=$1
  local url=$2
  for _ in $(seq 1 120); do
    ! curl -fsS "${url}" 2> /dev/null || return 0
    kill -0 "${server}" 2> /dev/null || return 1
    sleep 0.5
  done
  return 1
}

serve_and_check() {
  local prefix=$1
  local project=$2
  local logs=$3
  local label=$4
  HOME="${SAMPLE_HOME}" "${prefix}/bin/kwyckr" bundle "${project}" || fail "${label} cannot bundle the sample app"
  local page
  page="$(find "${project}/dist" -name index.html -type f | head -1)"
  [ -n "${page}" ] || fail "${label} published no index.html"
  echo "    ok   ${label} bundled the sample app"
  local launcher
  launcher="$(product_binary launcher)"
  local kyckr
  kyckr="$(product_binary presentKyckr)"
  local key="${prefix}.key"
  write_backend_key "${key}"
  local backend_port
  backend_port="$(free_port)"
  local backend_log="${logs}/start-${label}-backend.log"
  local start_backend=("${launcher}" --k --k-path "${kyckr}" serve "${project}" --production --key-file "${key}" --port "${backend_port}")
  local enforcement=os
  local proxy_profile="${project}/server/application.drill.json"
  local backend
  HOME="${SAMPLE_HOME}" "${start_backend[@]}" > "${backend_log}" 2>&1 &
  backend=$!
  trap 'stop_server '"${backend}"' || true' EXIT
  if ! await_backend "${backend}" "${backend_log}"; then
    show_server_log "${backend_log}"
    grep -q KY2113 "${backend_log}" || fail "${label} backend did not get ready"
    echo "    note ${label}: this host cannot confine handler egress (KY2113), so the backend starts again with egress enforcement proxy"
    enforcement=proxy
    printf '{"egress":{"enforcement":"proxy"}}\n' > "${proxy_profile}"
    backend_log="${logs}/start-${label}-backend-proxy.log"
    HOME="${SAMPLE_HOME}" "${start_backend[@]}" --profile drill --egress-floor proxy > "${backend_log}" 2>&1 &
    backend=$!
    trap 'stop_server '"${backend}"' || true' EXIT
    if ! await_backend "${backend}" "${backend_log}"; then
      show_server_log "${backend_log}"
      fail "${label} backend did not get ready with egress enforcement proxy"
    fi
  fi
  echo "    ok   ${label} backend got ready with handler egress enforcement ${enforcement}"
  local port
  port="$(free_port)"
  local log="${logs}/start-${label}.log"
  local server
  HOME="${SAMPLE_HOME}" "${launcher}" --kw --kw-path "${prefix}/bin/kwyckr" start "${project}" --backend "http://127.0.0.1:${backend_port}" --key-file "${key}" --port "${port}" > "${log}" 2>&1 &
  server=$!
  trap 'stop_server '"${server}"' || true; stop_server '"${backend}"' || true' EXIT
  local body
  if ! body="$(await_answer "${server}" "http://127.0.0.1:${port}/")"; then
    show_server_log "${log}"
    fail "${label} whole app did not answer within 60 s, or it exited early"
  fi
  node -e 'const served = JSON.parse(process.argv[1]); const stored = JSON.parse(require("node:fs").readFileSync(process.argv[2], "utf8")); process.exit(JSON.stringify(served) === JSON.stringify(stored) ? 0 : 1)' \
    "${body}" "${project}/server/data/notes.json" || fail "${label} served '${body}', not the stored data"
  echo "    ok   ${label} served the stored data: ${body}"
  trap - EXIT
  local stopped=yes
  stop_server "${server}" || stopped=no
  stop_server "${backend}" || stopped=no
  [ "${stopped}" = yes ] || fail "${label} whole app did not stop within 15 s of SIGTERM, so it was killed"
  wait "${server}" "${backend}" 2> /dev/null || true
  rm -f "${key}" "${proxy_profile}"
  echo "    ok   ${label} stopped on SIGTERM"
}

check_project_unchanged() {
  local project=$1
  local expected=$2
  local label=$3
  local actual
  actual="$(fingerprint "${project}")"
  if [ "${actual}" != "$(cat "${expected}")" ]; then
    diff <(cat "${expected}") <(printf '%s\n' "${actual}") >&2 || true
    fail "${label} changed the project's data or config"
  fi
  echo "    ok   the project's data and config are byte-identical after ${label}"
}

step_install_previous() {
  local work=$1
  install_binary "${work}/previous/artifact/bin/kwyckr" "${work}/prefix"
  check_installed "${work}/previous/artifact" "${work}/prefix"
}

step_sample_app() {
  local work=$1
  local logs=$2
  write_sample_app "${work}/prefix" "${work}/project"
  serve_and_check "${work}/prefix" "${work}/project" "${logs}" previous
  commit_sample_app "${work}/project"
  fingerprint "${work}/project" > "${work}/project.sums"
  kept_fingerprint "${work}/project" > "${work}/kept.sums"
  cp "${work}/project.sums" "${work}/kept.sums" "${logs}/"
  echo "    recorded $(wc -l < "${work}/project.sums" | tr -d ' ') project files"
}

check_kept_unchanged() {
  local project=$1
  local expected=$2
  local label=$3
  local actual
  actual="$(kept_fingerprint "${project}")"
  if [ "${actual}" != "$(cat "${expected}")" ]; then
    diff <(cat "${expected}") <(printf '%s\n' "${actual}") >&2 || true
    fail "${label} changed the app's data or config"
  fi
  echo "    ok   server/data/notes.json, .env and package.json are byte-identical after ${label}"
}

step_install_candidate() {
  local work=$1
  install_binary "${work}/candidate/artifact/bin/kwyckr" "${work}/prefix"
  check_installed "${work}/candidate/artifact" "${work}/prefix"
}

step_run_candidate() {
  local work=$1
  local logs=$2
  write_sample_app "${work}/prefix" "${work}/project"
  kept_fingerprint "${work}/project" > "${work}/kept.sums"
  cp "${work}/kept.sums" "${logs}/"
  serve_and_check "${work}/prefix" "${work}/project" "${logs}" candidate
  check_kept_unchanged "${work}/project" "${work}/kept.sums" "running the candidate"
}

step_upgrade() {
  local work=$1
  local logs=$2
  step_install_candidate "${work}"
  check_project_unchanged "${work}/project" "${work}/project.sums" "the upgrade"
  migrate_sample_app "${work}/prefix" "${work}/project"
  check_kept_unchanged "${work}/project" "${work}/kept.sums" "the migration"
  serve_and_check "${work}/prefix" "${work}/project" "${logs}" candidate
  check_kept_unchanged "${work}/project" "${work}/kept.sums" "running the candidate"
}

step_rollback() {
  local work=$1
  local logs=$2
  local version=$3
  rm -rf "${work}/previous"
  fetch_previous "${version}" "${work}"
  install_binary "${work}/previous/artifact/bin/kwyckr" "${work}/prefix"
  check_installed "${work}/previous/artifact" "${work}/prefix"
  revert_sample_app "${work}/project"
  check_project_unchanged "${work}/project" "${work}/project.sums" "the rollback"
  serve_and_check "${work}/prefix" "${work}/project" "${logs}" rollback
  check_project_unchanged "${work}/project" "${work}/project.sums" "running the rolled-back release"
}

step_uninstall() {
  local work=$1
  rm -f "${work}/prefix/bin/kwyckr"
  [ ! -e "${work}/prefix/bin/kwyckr" ] || fail "the binary survived uninstall"
  local remaining
  remaining="$(find "${work}/prefix" -type f | wc -l | tr -d ' ')"
  [ "${remaining}" = "0" ] || fail "uninstall left ${remaining} file(s) behind"
  echo "    ok   uninstall left nothing behind"
}

drill_without_upgrade() {
  local candidate=$1
  local work=$2
  local logs=$3
  echo "SKIPPED: the upgrade from ${RELEASE_WITHOUT_KWYCKR_ARCHIVES} and the rollback to it, because that release has no kwyckr archives"
  run_step verify-candidate step_verify_first_candidate "${candidate}" "${work}"
  run_step install-candidate step_install_candidate "${work}"
  run_step run-candidate step_run_candidate "${work}" "${logs}"
  run_step uninstall step_uninstall "${work}"
  echo "PASS: release lifecycle drill of the candidate, without the upgrade from ${RELEASE_WITHOUT_KWYCKR_ARCHIVES}"
}

drill_with_upgrade() {
  local from=$1
  local candidate=$2
  local work=$3
  local logs=$4
  run_step verify-candidate step_verify_candidate "${candidate}" "${work}"
  run_step install-previous step_install_previous "${work}"
  run_step sample-app step_sample_app "${work}" "${logs}"
  run_step upgrade step_upgrade "${work}" "${logs}"
  run_step rollback step_rollback "${work}" "${logs}" "${from}"
  run_step uninstall step_uninstall "${work}"
  echo "PASS: release lifecycle drill ${from} -> candidate -> ${from}"
}

drill() {
  local from=$1
  local candidate=$2
  local logs=$3
  command -v node > /dev/null 2>&1 || fail "the sample app's Yon handler needs node on PATH"
  command -v git > /dev/null 2>&1 || fail "the drill reverts the sample app's migration with git"

  local work
  work="$(mktemp -d "${TMPDIR:-/tmp}/kwyckr-lifecycle-XXXXXX")"
  trap 'rm -rf "'"${work}"'"' EXIT
  if [ -z "${from}" ]; then
    from="$(latest_release)"
    touch "${work}/from-latest"
  fi
  write_machine_settings "${work}"
  echo "lifecycle drill: previous release ${from} on $(platform_arch)-$(platform_os)"
  echo "log: ${logs}/lifecycle-drill.log"

  if [ "${from}" != "${RELEASE_WITHOUT_KWYCKR_ARCHIVES}" ]; then
    run_step fetch-previous fetch_previous "${from}" "${work}"
  fi
  if [ -z "${candidate}" ]; then
    run_step build-candidate build_candidate "${work}"
    candidate="${work}/candidate.tar.gz"
  fi
  if [ "${from}" = "${RELEASE_WITHOUT_KWYCKR_ARCHIVES}" ]; then
    drill_without_upgrade "${candidate}" "${work}" "${logs}"
    return
  fi
  drill_with_upgrade "${from}" "${candidate}" "${work}" "${logs}"
}

main() {
  local from="${DRILL_FROM:-}"
  local candidate=""
  local logs=""
  while [ $# -gt 0 ]; do
    case "$1" in
      --from) from=$2; shift 2 ;;
      --candidate) candidate="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"; shift 2 ;;
      --log-dir) logs=$2; shift 2 ;;
      -h | --help) usage; return 0 ;;
      *) usage >&2; fail "unknown argument $1" ;;
    esac
  done
  [ -n "${logs}" ] || logs="${LOG_ROOT:-${RUNNER_TEMP:-${TMPDIR:-/tmp}}}/KWYCKR/lifecycle-drill-$(date -u +%Y%m%d-%H%M%S)"
  mkdir -p "${logs}"
  logs="$(cd "${logs}" && pwd)"
  drill "${from}" "${candidate}" "${logs}" 2>&1 | tee -a "${logs}/lifecycle-drill.log"
}

main "$@"
