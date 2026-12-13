# KWYCKR tickets from the launcher checks (KW-HOME1, 2026-12-12)

Source: launch-checks/REPORT.md, check 7 (check-7/events.log). YC-LAUNCH1 placed findings 1, 2 and 5 in KWYCKR; all three
are older than its change. Code references are at KWYCKR develop f07e12fc3. KYCKR references are at 27d3a1ade3ac, and
YCKR references at 73ddfba03, the YCKR revision KWYCKR develop pins. Everything here comes from reading the code; nothing
was changed.

## KW ticket 1: a short 403 after the backend restarts (finding 1)

What the user sees: kyckr runs under `yckr --kw --k serve`, then dies and is started again by yckr. For up to one status
poll after it is back, a backend route such as GET /items answers `403 Forbidden` with the text "This server answers only
the Tachyon development server that started it.". In check 7 this happened twice in about 1 s (19:32:36 to 19:32:37);
after that the route answered 200. A browser page that calls the API in that window shows an access error, not "try
again".

Cause:
- kyckr makes a new secret at each start: KYCKR crates/kyckr/src/server/backend_guard.rs:16-23 compares the secret
  header with its own, and :33-40 answers 403 with REFUSED (:12-13). The restarted kyckr has the same port and a new
  secret.
- kwyckr still holds the old secret until its status watch adopts the new record. It polls every
  StatusRoute::POLL_INTERVAL_MS = 5,000 ms (YCKR crates/yckr-serve/src/status_route.rs:5, used in kwyckr-cli
  status_watch.rs:27). check_current (status_watch.rs:40-48) sees the lost status, and follow_record / RecordFollow::next
  (record_follow.rs:30-36) reads the new record. adopt (status_watch.rs:55-63) then points the switch at the new address
  and secret. Until then every request carries the old secret. So the window is up to one poll interval (5 s), not only
  the 1 s seen here.
- kwyckr passes the backend's 403 through unchanged. The decision is in kwyckr's forwarder:
  crates/kwyckr/src/page_server/backend_forwarder.rs:51-55 `forward_with` answers the absence (503) only when
  `forward_to` gives None. `settled` (:154-163) turns every `ForwardAttempt::Answered` response into Some, including the
  guard's refusal.

What kwyckr should answer in the switch window: 503 Service Unavailable, the same absence answer it already gives
while the backend is down (BackendAbsence::Missing, backend_absence.rs), with `cache-control: no-store`, so the client
can try again.

Smallest fix (three repos, so it goes through the hub):
1. YCKR yckr-serve: one shared name for a header that marks the guard's refusal, next to the existing shared backend
   contracts (for example in status_route.rs or a new backend_guard contract file). Both products then read the same
   constant.
2. KYCKR backend_guard.rs `refused()` (:33-40): add that header to the 403.
3. KWYCKR backend_forwarder.rs `settled` (:154-163): an Answered response that carries the header counts as "no
   answer" (None), so `forward_with` (:54) gives the 503 absence answer. A real 403 from the application has no such
   header and still passes through.
Optional, same KWYCKR slice: when the forwarder sees the marked refusal, wake the status watch so that it reads the
backend record now instead of at the next 5 s poll. This makes the window shorter; the 503 above already makes it
correct.
Not proposed: matching the 403 by its body text. That is fragile, and the text lives in another repo.
Test: a kwyckr test where the backend answers the guard's marked 403 gives 503 with the absence text, and an
unmarked 403 from the application is passed through unchanged.

## KW ticket 2: the 503 hint in the combined form says to start the backend by hand (finding 2)

What the user sees: under `yckr --kw --k serve`, while yckr restarts kyckr, a backend route answers 503 with "No backend
is linked to this frontend. Start the backend: yckr --k serve <root>". yckr is already starting it again, so the advice
is wrong, and following it starts a second backend.

Where: crates/kwyckr-cli/src/linked_server.rs:60-72 `links(root)` builds `BackendAbsence::Missing { hint }` with the
fixed text "Start the backend: {yckr --k} serve {root}" (:66-70). The hint is chosen at bind time (:35), before kwyckr
looks for a backend (:38 `plan.choice.find`). It also stays fixed for the life of the server
(BackendForwarder::absence, backend_forwarder.rs:20-23).

Smallest fix: one hint text that is true in both forms, so nothing needs to change at run time. For example: "The
backend is not answering. If yckr started it, it is starting again; try again in a moment. Otherwise start it with:
yckr --k serve <root>". It is a one-line change in linked_server.rs:66-70 plus the tests that compare the text
(kwyckr-cli tests/it/frontend_link.rs:90 and frontend_switch.rs:155, and the B2 test backend_down.rs). A larger fix, choosing the hint after `find`
(a found peer means it is starting again), needs the absence to be replaceable at run time, and that is not the smallest
change.

## KW ticket 3: kwyckr's lines can be cut by other output on the same terminal (finding 5)

What the user sees: kwyckr and yckr write to one terminal. In check 7 kwyckr's line "yckr: kwyckr 26.46.02 ready at
http://127.0.0.1:18931/, linked to kyckr 26.46.02 at 127.0.0.1:51964" came out as two lines, with yckr's status line in
the middle: "... at 127.0.0.yckr: kyckr 26.46.02 ready at 127.0.0.1:51964", then "1:51964". A person reads a broken
line, and a script that waits for the whole ready line misses it.

Cause: these lines use `eprintln!` with format arguments, for example linked_server.rs:97-102 (the cut line) and :82-87,
record_follow.rs:60-63 and :83, and status_watch.rs:72. Standard error is not buffered, so the formatted parts can go out
in several write calls; Display of SocketAddr writes the address in pieces, which matches the cut inside "127.0.0.". A
write from yckr can land between two of these calls. ProductOutput::line (YCKR crates/dyckr-cli/src/utils/
product_output.rs at 73ddfba03) has the same gap: `writeln!` writes the text and the newline separately.

Smallest fix: format the whole line, newline included, into one String, and send it with a single `write_all` on a
locked stderr. A write of under 512 bytes to a pipe is then atomic on macOS and Linux, so no other writer can land inside
it. In KWYCKR, put the user-facing lines of linked_server.rs, record_follow.rs and status_watch.rs through
ProductOutput::line, which CLAUDE.md already asks for (they use eprintln! today), and fix ProductOutput::line once in
YCKR's dyckr-cli (format, then one write_all). YCKR's own status lines (status_lines.rs) need the same treatment; that
part is YCKR's.
Test: a unit test that ProductOutput::line hands its writer exactly one write with the full line and its newline
(a counting writer).

Old product names seen in the same output ("Tachyon server ready at", "Tachyon development server" in KYCKR's REFUSED
text) are already in tickets/KW-old-names.md and are not repeated here.
