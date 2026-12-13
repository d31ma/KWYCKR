# Launcher rows for YCKR (from KW-HOME1, 2026-12-12)

Source: KWYCKR B2 table /Volumes/ANVIL/Logs/KWYCKR/kw-home1/b2/launcher-rows.tsv. These are the old `ty serve` / `ty start`
tests in KWYCKR crates/tachyon-cli that B2 deletes. After B2 the behaviour belongs to the yckr launcher (crates/yckr).
Old tests: read them at KWYCKR 04c86ff43 (its tests and sources are the same at 5efb50e9d; only the YCKR pin in its Cargo.toml changed), for example
`git -C ~/Developer/AnvilTargets/git/KWYCKR show 04c86ff43:crates/tachyon-cli/tests/it/split_serve.rs`.
YCKR references are at YCKR origin/develop 78a47aadb. Everything below was found by reading code, not by running it.
Hub rule (2026-12-12): tests first; where a test shows that yckr lost old behaviour, the default is to restore it in YCKR.
For 707 and 711 the hub asks the President if restoring has a real cost.

## A. Stop during start or restart (default: restore quiet exit 0)

### Row 544: `tests/it/backend_start_stop.rs a_stop_during_the_backend_start_ends_ty_serve_quietly` (KWYCKR crates/tachyon-cli)

- Old behaviour: SIGINT to ty serve while its backend is still binding (slow probe) ends ty serve with code 0, prints no KW2116, no 'stopped before it was ready' and no stop line, and leaves no backend or probe after 1 s.
- YCKR today: no YCKR test. Kwyckr side only: crates/kwyckr-cli/tests/it/linked_start_stop.rs:103 a_stop_during_the_linked_start_ends_kwyckr_serve_quietly_and_ends_tsc
- Reading: Reading YCKR combined_supervisor.rs:39 and :64: a stop before kyckr's ready event ends backend_run, and yckr then prints 'yckr: kyckr did not get ready (exit N)' and exits with max(N, 1). So yckr today is not quiet and not exit 0 in this case (read, not run). Likely a YCKR defect, not only a missing test.
- Proposed: route to YC-TESTS1: combined-form test that SIGINT during kyckr's start ends yckr quietly with 0 and leaves no product; fix CombinedSupervisor if it fails

### Row 545: `tests/it/backend_start_stop.rs a_stop_during_the_backend_start_ends_ty_serve_no_watch_quietly` (KWYCKR crates/tachyon-cli)

- Old behaviour: The same quiet stop during the backend start as row 544, with ty serve --no-watch.
- YCKR today: no YCKR test (same as 544)
- Reading: Under yckr the frontend is not started yet while kyckr starts, so --no-watch makes no difference; this row collapses into 544.
- Proposed: route to YC-TESTS1 together with 544 (one test is enough)

### Row 547: `tests/it/backend_start_stop.rs a_stop_during_a_backend_restart_ends_ty_serve_and_the_new_backend` (KWYCKR crates/tachyon-cli)

- Old behaviour: SIGINT to ty serve while a killed backend is being started again ends ty serve with code 0 and the new backend and its probe within 1 s.
- YCKR today: no YCKR test
- Reading: Reading YCKR supervisor.rs:119 wait_or_stop and combined_supervisor.rs after_backend_end: a stop during the restart wait returns the crash's exit code, and a stop while the new kyckr starts ends with kyckr's stop code; in the combined form a non-zero backend code wins over kwyckr's. So yckr probably does not exit 0 here (read, not run).
- Proposed: route to YC-TESTS1: combined-form test 'a stop during a kyckr restart ends yckr with 0 and leaves no product'

## B. Kill and forced exit (default: restore)

### Row 546: `tests/it/backend_start_stop.rs a_forced_exit_of_ty_serve_during_bind_leaves_no_backend_behind` (KWYCKR crates/tachyon-cli)

- Old behaviour: A second SIGINT to ty serve during the backend bind exits at once with 130, and the backend and its probe are gone within 16 s.
- YCKR today: partial: crates/yckr/tests/supervision.rs:647 a_killed_launcher_leaves_no_product
- Reading: 647 matches 'launcher gone -> product gone within 5 s' (SIGKILL of yckr, product sees stdin close). Not covered: a second Ctrl-C (yckr has no forced-exit rule; it waits up to grace + 1 s), exit code 130, the combined form, a product that is still starting, and a grandchild (probe) of the product.
- Proposed: route to YC-TESTS1: combined form, kill yckr while kyckr is still starting, assert no product left; decide whether a second signal should exit at once with 130

## C. A product that ignores the stop (default: restore)

### Row 511: `src/local_backend.rs tests::a_backend_that_ignores_the_stop_is_left_at_the_deadline` (KWYCKR crates/tachyon-cli)

- Old behaviour: When ty start's in-process backend ignores the stop, the stop still ends at the deadline (not before, at most 50 ms after) and returns Ok.
- YCKR today: no YCKR test. Code after B2: YCKR crates/yckr/src/product_process.rs stop_within (kill after Supervisor::STOP_WAIT = grace + 1,000 ms, supervisor.rs:34)
- Reading: After B2 there is no in-process backend in KWYCKR (LocalBackend is only in tachyon-cli, used by ty start); kyckr runs as a child of yckr. YCKR has no test where a product ignores shutdown and stdin close and is killed at the deadline. The nearest, product_process.rs:256 a_product_that_refuses_the_token_and_hangs_is_stopped_within_the_bound, covers the token-refusal kill path, not the stop path.
- Proposed: route to YC-TESTS1: add a fake-product mode that ignores shutdown and stdin close, and assert yckr kills it within grace + 1 s and exits

### Row 512: `src/local_backend.rs tests::a_backend_that_ignores_the_stop_logs_a_stop_problem` (KWYCKR crates/tachyon-cli)

- Old behaviour: When the backend ignores the stop and is left at the deadline, ty logs one runtime.backend_stop_problem event on standard error.
- YCKR today: no YCKR test; no YCKR code either (ProductProcess::stop_within kills without a line)
- Reading: yckr prints nothing when it has to kill a product after the grace, so the behaviour has no home today. Feature gap, not only a test gap.
- Proposed: route to YC-TESTS1 (hub to decide whether yckr should say once that it killed a product after the grace)

## D. Partial covers: add the missing checks

### Row 706: `tests/it/split_serve.rs ty_serve_runs_its_backend_as_one_child_and_stops_it_with_the_server` (KWYCKR crates/tachyon-cli)

- Old behaviour: ty serve starts exactly one backend child, and on SIGTERM ty serve exits with success and the backend is gone within 10 s.
- YCKR today: crates/yckr/tests/supervision.rs:384 the_combined_form_starts_the_backend_first_and_the_frontend_after_it_is_ready; :175 sigterm_stops_a_supervised_product_within_one_grace; :428 when_the_frontend_exits_the_backend_stops_and_its_code_is_the_result
- Reading: 384: order is exactly one 'kyckr start' then kwyckr, exit 0, stopped-kyckr and stopped-kwyckr written (the stop comes from kwyckr ending, not from a signal). 175: SIGTERM to yckr ends a single supervised product with 0. Not covered: SIGTERM to yckr in the combined form stopping both (claimed in 0c21ea9's message, no test).
- Proposed: route to YC-TESTS1: one combined-form SIGTERM test (exit 0, both stopped)

### Row 709: `tests/it/split_serve.rs a_backend_start_failure_shows_its_problem_once` (KWYCKR crates/tachyon-cli)

- Old behaviour: When the backend cannot start (duplicate route), ty serve exits 1, shows the problem exactly once on standard error, never says 'stopped before it was ready', and prints nothing on standard output.
- YCKR today: crates/yckr/tests/supervision.rs:443 when_the_backend_cannot_start_the_frontend_never_starts; :723 product_logs_on_standard_error_reach_the_terminal
- Reading: 443: yckr exits with kyckr's code (5), says 'yckr: kyckr did not get ready (exit 5)', kwyckr never starts. 723: a product's standard error reaches the terminal and not standard output. Not covered: the problem text appears exactly once, and standard output is empty in the combined form. Note: yckr adds its own generic 'did not get ready' line, close to the phrase the old test forbade.
- Proposed: route to YC-TESTS1: add 'once' and 'stdout empty' assertions to 443

## E. Design gaps (hub puts the choice to the President if restoring has a real cost)

### Row 707: `tests/it/split_serve.rs ty_serve_gives_its_backend_handlers_the_port_from_the_command_line` (KWYCKR crates/tachyon-cli)

- Old behaviour: ty serve --port 0 makes the backend handlers see server.port 0 from the command line, not the 8080 in server/application.json.
- YCKR today: no YCKR test; crates/yckr/tests/supervision.rs:408 proves the opposite design (backend gets 'serve <root>' only, --port goes to kwyckr)
- Reading: Under yckr the --port is the frontend's; kyckr gets no --port on its first start (Supervisor::same_port adds kyckr's own learned port only on a restart). So handlers see kyckr's own setting, not the command-line port. No ADR or plan records that handlers should stop seeing the command-line port.
- Proposed: hub decision: accept as GONE (record it) or have yckr pass the public port to kyckr; route to YC-TESTS1

### Row 711: `tests/it/split_serve.rs restarts_that_keep_failing_keep_pages_working_and_answer_502` (KWYCKR crates/tachyon-cli)

- Old behaviour: When the backend keeps failing to start again, ty serve keeps pages at 200, answers the API with 502 'try again in a moment', retries after 500, 1000 and 2000 ms, shows the problem once, and stops cleanly.
- YCKR today: partial: crates/yckr/src/restart_policy.rs:57 the_waits_grow_from_half_a_second
- Reading: 57 matches the waits 500, 1000, 2000 ms. Conflict: launcher protocol v1 README section 7 says a product that never sent ready is not restarted and yckr gives up after 5 exits in 60 s; Supervisor::ends_launcher (supervisor.rs:109) checks this per run, so a restarted kyckr that fails before ready ends the backend, and CombinedSupervisor then stops kwyckr. So under yckr the pages stop; the old behaviour is not kept. No test of 'problem shown once' or of the 502 text.
- Proposed: hub decision: GONE by launcher protocol v1 section 7 (draft spec) or change yckr; route to YC-TESTS1

## F. Finding to decide

### Row 702: `tests/it/serve_production.rs a_production_ty_serve_starts_its_backend_with_the_production_flag` (KWYCKR crates/tachyon-cli)

- Old behaviour: With NODE_ENV=production, ty serve starts its backend child with --production.
- YCKR today: decision: YCKR 0c21ea9 'S5-7e: combined form' (--production refused) and crates/yckr-contracts/src/launcher_refusals.rs:7 ('--kw --k is for local runs only; for production run yckr --k serve --production ... and yckr --kw start --backend ...'); test crates/yckr/tests/supervision.rs:463 the_combined_form_refuses_other_commands_production_and_static_preview
- Reading: 463 asserts start --production gets exit 2 and starts nothing. Gap: NODE_ENV=production with yckr --kw --k serve is neither refused nor passed on: kwyckr reads NODE_ENV (serving_policy.rs), kyckr gets 'serve <root>' only and KYCKR crates do not read NODE_ENV, so the frontend runs in production mode and the backend does not.
- Proposed: route to YC-TESTS1: refuse (or warn on) NODE_ENV=production in the combined form, with a test

## Already covered (no work)

- 703: supervision.rs:408 the_combined_backend_gets_serve_and_the_root_only.
- 708: supervision.rs:647 a_killed_launcher_leaves_no_product.
- 710: restart covered by supervision.rs:282; the 503 answer while kyckr is down gets a kwyckr-cli test in KWYCKR B2.
