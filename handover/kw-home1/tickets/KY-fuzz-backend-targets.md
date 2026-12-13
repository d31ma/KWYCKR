# KY ticket: backend fuzz targets (the KYCKR half of KWYCKR's fuzz/)

Written by KW-HOME1, 2026-12-12, read-only facts. KW-HOME1 does not touch KYCKR.

## Short answer

KYCKR develop (34fb8fdb3) ALREADY has the four backend targets, their seeds and both fuzz jobs. Nothing must move.
The KYCKR session only needs to confirm the points below. KWYCKR's B2 then drops these four targets from its own fuzz/.

## The four targets

| Target | KWYCKR today calls | KYCKR develop calls | Seeds (fuzz/corpus/<target>) |
|---|---|---|---|
| handler_frame | tachyon_core::yon_fuzzing::decode_response_frame | kyckr::yon_fuzzing::decode_response_frame | 3 files; seed-response.bin differs: KYCKR's is newer (d9e91ff5b "the handler response seed says protocol_version 2"), keep KYCKR's |
| managed_resource_headers | tachyon_core::yon_fuzzing::managed_resource_headers | kyckr::yon_fuzzing::managed_resource_headers | 1 file, same |
| application_config | tachyon_core::fuzzing::application_configuration (kwyckr::fuzzing -> yckr_source::application) | kyckr::yon_fuzzing::application_configuration | 3 files, same |
| yon_annotations | yon part: compile_yon_annotations for js ts py php java kt cs rs | the same yon part, extensions js ts py php java kt cs rs | 6 files, same |

## Jobs

- KYCKR .github/workflows/rust-ci.yml:396 loops over the four targets; fuzz-scheduled.yml:26 has them in its matrix.
- KWYCKR rust-ci.yml:1490 and fuzz-scheduled.yml:26 list all six; B2 cuts both lists to template_frontend,
  native_planner and tac_annotations (below).
- release-extras' fuzz group runs a target only when the commit's fuzz/Cargo.toml has it (lines 530-536), so it
  needs no change for either repo.

## What stays in KWYCKR (B2 does it, not KYCKR)

- template_frontend and native_planner, calling kwyckr::fuzzing directly (fuzz/Cargo.toml depends on kwyckr with
  feature "fuzzing" instead of tachyon-core).
- The Tac half of today's yon_annotations target (compile_tac_annotations for swift, and for js ts kt cs rs) becomes a
  new KWYCKR target `tac_annotations`, seeded from the same 6 yon_annotations seeds.
- kwyckr::fuzzing::compile_yon_annotations and application_configuration then have no caller; B2 removes them.

## Please confirm (KYCKR session)

1. KYCKR's yon_annotations target is meant to drop the Tac half (yes, if Tac lowering is KWYCKR's).
2. KYCKR's seed-response.bin is the current protocol (version 2).
