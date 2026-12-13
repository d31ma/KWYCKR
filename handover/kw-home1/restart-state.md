# KW-HOME1 state before the Mac restart (2026-12-12)

- Worktree /Volumes/ANVIL/Worktrees/KWYCKR/kw-home1, branch feat/kw-home1-part-b at f07e12fc3 (pushed; equals
  develop). Clean: no uncommitted work. No job, VM or background task is running for this session.
- B1 is done (P13 on develop as f07e12fc3).
- B2 is prepared only, in /Volumes/ANVIL/Logs/KWYCKR/kw-home1/b2/: b2-edits.patch (sha256 5db69d6c...),
  apply-b2.sh, b2-deletions-534.txt, B2-PLAN.md, launcher-rows-for-yckr.md, KW-SITE1-brief.md. The patch base is
  KW-PIN1's local head 04c86ff43 (the dry run applied cleanly).
- Next step: wait for the hub's "resume". Then: if KW-PIN1's head moved, move the patch the same way (re-export
  orig/ at the new head, re-apply, redo the conflicting hunks, dry run on a throwaway clone). No build before the
  hub's B2 go. B2 waits for: KW-PIN1 merged, KW-SITE1, the YCKR launcher rows (YC-LAUNCH1), PLAT-LANES2.
- Start again: nothing to restart. Check the disk floor (15 GiB) before any heavy job.

## Update 2026-12-12 19:35: launcher checks (folder removed 19:34:53, hub)
- Checks 6 to 9 of /Volumes/ANVIL/Logs/YCKR/yc-launch1/manual-checks.md PASS (launch-checks/REPORT.md); the hub confirmed.
- Keep /Volumes/ANVIL/Builds/targets/kw-home1-launch (2.3 GiB) until the hub says. If YC-LAUNCH1 changes code for
  finding 1 (short 403), repeat check 7 with a yckr built from the sha the hub sends: export it with git archive into
  kw-home1-launch/src/yckr-<sha>, build with build.zsh's yckr step into target-yckr, and run run_checks.py (check 7 only).
  If the hub says no change, remove the folder (lsof check first, one log line in cleanup.log).
