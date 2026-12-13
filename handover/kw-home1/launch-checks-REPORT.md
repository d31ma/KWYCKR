# KWYCKR launcher checks 6 to 9 with the real programs (KW-HOME1, 2026-12-12 19:32)

Programs (debug builds, target /Volumes/ANVIL/Builds/targets/kw-home1-launch, build.log):
- yckr from YCKR 3f7fa623c7962cbbb625e64e0bf2fa3f6e9fade1 (git archive export, fix/yc-launch1-launcher-stops)
- kwyckr from KWYCKR f07e12fc32768b2688eb7783b08e2a155cc5b309 (develop; clean worktree), sha256 ed9129785997...
- kyckr from KYCKR 27d3a1ade3ac (develop; git archive export), sha256 776c886afb84...

Setup: a temporary HOME under $TMPDIR (Library/Caches mode 700, removed after the run). Engines were staged in
$HOME/Library/Caches/yckr/{kw,k}/0.0.0-local/macos-arm64/ with their .sha256 records (XDG_CACHE_HOME=$HOME/Library/Caches),
and project/yckr.lock pins kw and k to 0.0.0-local. The project has one page `/` and one JavaScript controller for GET /items.
For the break, ShopController.js changes /shop to /items. Project: project-design/project. Runner: run_checks.py.
"Ctrl-C" is SIGINT to yckr's process group, as a terminal sends it. "Left" means `pgrep -fl <temp home>`.
Logs: check-6 to check-9 (events.log, stderr.txt, stdout.txt), checks.log, summary.txt.

| Check | Command | Seen | rc | Result |
|---|---|---|---|---|
| 6 (row 706) | `yckr --kw --k serve <root> --port 18931`, both ready, `kill -TERM <yckr pid>` | yckr ended in the same second; no process left 10 s later | 0 | PASS |
| 7 (row 711) | same start; break the backend, `kill -9 <kyckr pid>`; curl / and /items during the retries; fix; Ctrl-C | `kyckr exited (exit 137), retry in 0.5 s`, `(exit 1), retry in 1 s`, `(exit 1), retry in 2 s`; `/` 200 three times, `/items` 503 three times; /items 200 again 3.7 s after the fix; no process left after 1 s | 0 | PASS |
| 8 (row 702) | `NODE_ENV=production yckr --kw --k serve <root>` | one line naming NODE_ENV=production (`--kw --k is for local runs only, and NODE_ENV=production asks for production; ...`); no `running` line; no process | 2 | PASS |
| 9 | `yckr --kw serve <root>`, Ctrl-C | `kwyckr ... ready at http://127.0.0.1:8080/, no backend: ...`; no process left after 1 s | 0 | PASS |

## Findings (not part of the expected lines; for the hub to route)

1. A short 403 after the backend comes back (check 7). From 19:32:36 to 19:32:37 /items answered
   `403 Forbidden` twice, and only after that 200. The sequence was: kyckr restarted on the same port; the frontend
   still sent the old secret; yckr then printed `backend not answering status` and `switched to kyckr ... at
   127.0.0.1:51964`. So for about 1 s a user gets 403 ("This server answers only the ... development server that started
   it") instead of 503. Proposed: kyckr keeps its secret on a restart, or yckr points kwyckr at the new secret before
   kyckr answers, or kwyckr answers 503 when the backend answers 403.
2. The 503 text in the combined form says `Start the backend: yckr --k serve <root>`, even while yckr itself is restarting
   the backend. In the combined form the hint misleads.
3. Every combined start prints `yckr: kwyckr lost its backend` before `yckr: frontend linked` (checks 6 and 7), and
   the single form prints it as well (check 9). No backend was lost; the line is false.
4. Every stop prints `yckr link: writing to the launcher failed: Broken pipe (os error 32)` (checks 6, 7 and 9: once or
   twice). The products write to the link after yckr has closed it; at a normal stop this line is noise.
5. Lines from two writers can mix: check 7 shows kwyckr's ready line cut in two by yckr's status line
   (`... at 127.0.0.yckr: kyckr 26.46.02 ready at 127.0.0.1:51964` then `1:51964`). A script that waits for a whole
   line can miss it.
Old product names are still visible (`Tachyon server ready at`, `Tachyon development server` in the 403 text); they are
already listed in tickets/KW-old-names.md.
