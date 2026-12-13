#!/bin/zsh
set -euo pipefail

worktree=${1:-/Volumes/ANVIL/Worktrees/KWYCKR/kw-home1}
plan=/Volumes/ANVIL/Logs/KWYCKR/kw-home1/b2
fixtures_from=crates/tachyon-core/tests/fixtures/behavior/authored/js/server
fixtures_to=crates/kwyckr/tests/fixtures/behavior-providers

step() { print -r -- "=== $1 $(date '+%H:%M:%S')"; }

cd "$worktree"
if [[ -n "$(git status --porcelain)" ]]; then
  print -r -- "stop: the worktree is not clean"
  exit 1
fi

step "move the behavior provider fixtures into kwyckr"
for file in setups/ApplicationAdaptersSetup.js helpers/ApplicationSettings.js helpers/ApplicationValues.js \
  delegates/BehaviorChecksDelegate.js remotes/CatalogClient.js delegates/CatalogDelegate.js setups/CatalogSetup.js \
  helpers/InputService.js helpers/ProductInput.js entities/ProductEntity.js stores/ProductQueriesStore.js; do
  mkdir -p "$fixtures_to/${file:h}"
  git mv "$fixtures_from/$file" "$fixtures_to/$file"
done

step "split the fuzz targets"
git mv fuzz/corpus/yon_annotations fuzz/corpus/tac_annotations
git rm -r -q fuzz/corpus/handler_frame fuzz/corpus/application_config fuzz/corpus/managed_resource_headers
git rm -q fuzz/fuzz_targets/handler_frame.rs fuzz/fuzz_targets/yon_annotations.rs \
  fuzz/fuzz_targets/application_config.rs fuzz/fuzz_targets/managed_resource_headers.rs

step "remove the six crates and the backend storage script"
git rm -r -q crates/tachyon-cli crates/tachyon-core crates/kyckr crates/kyckr-cli crates/kyckr-handler crates/kyckr-storage
git rm -q scripts/test-managed-storage.mjs

step "remove the backend start code that only the old binary used (row 534)"
git rm -q $(cat "$plan/b2-deletions-534.txt")

step "apply the edits"
git apply --3way --cached -p2 "$plan/b2-edits.patch"
git checkout-index -f -- $(git diff --cached --name-only --diff-filter=AM)

step "left for the gated build: Cargo.lock and fuzz/Cargo.lock"
print -r -- "run through mac-heavy: cargo metadata --locked fails until the lock is updated;"
print -r -- "  cargo update --workspace (only removes the deleted members) and"
print -r -- "  (cd fuzz && cargo update -p kwyckr-fuzz) for the renamed fuzz package"
git status --short | wc -l
