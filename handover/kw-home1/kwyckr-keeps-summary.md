# kwyckr-keeps proof (KW-HOME1, 2026-12-12)

Question: for each of the 203 B2 rows that KYCKR's t5-proof.tsv (sha256 9d59e9c9...0626b35) answers "kwyckr-keeps",
where does the test live in KWYCKR?

Commit read: 5efb50e9d, the head of fix/kw-pin1-yckr-develop in the KWYCKR shared clone (origin has df7fb0953 for that
branch). Rerun at develop f07e12fc3 gives the same files and names. Read only: one `git grep` per commit.

## Result

- 203 rows. 201 found (326 test lines, because one old test can map to several new tests or cases). 2 not found.
- By old crate: tachyon-core 123 of 123 found; tachyon-cli 78 of 80 found.
- An independent sub-agent check read each claimed file with `git show 5efb50e9d:<file>` and confirmed all 326 lines
  (kwyckr-keeps-check.tsv). Its first pass found 51 wrong line numbers (the name was right, but the line was a helper fn
  or another case block). The script was fixed; after that all 326 lines match.

## Not found (2 rows)

| Row | Old test | Reason |
|---|---|---|
| 625 | tachyon-cli[it]::init_wizard::every_generated_combination_passes_its_tests_with_coverage_and_builds::server_python_go_java_kotlin | Server-only case (`--realm server`), no frontend half. Needs the YCKR coverage fix (client coverage counts server/ classes) and the pin; hub decision "widen later". |
| 626 | tachyon-cli[it]::init_wizard::every_generated_combination_passes_its_tests_with_coverage_and_builds::server_cpp | Same as 625. |

## Files

- kwyckr-keeps-proof.tsv: b2_row, old_test, old_file, test_now, file_line_now, found, commit, note.
- kwyckr-keeps-check.tsv: the sub-agent's check (verdict per line; its FAIL lines are the 51 fixed line numbers).
- keeps_proof.py (`python3 -I keeps_proof.py <commit>`), check_keeps.py, check_keeps_hint.py.
