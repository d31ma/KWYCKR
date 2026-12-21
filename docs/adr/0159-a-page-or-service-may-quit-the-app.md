# ADR 0159: A Page or a Service May Quit the App

- Status: Proposed
- Date: 2026-12-21
- Amends: [ADR 0152](0152-a-tray-icon-may-open-a-page-in-a-small-window.md)
  point 5 (window controls answer only the main window; quit is not a window
  control, so a tray page may use it).
- Keeps: [ADR 0107](0107-a-tray-icon-is-declared-in-the-manifest.md) (the
  host menu's Quit stays the default way out).
- Needs: a grant member in YCKR `NativeApplication`.

## Context

A tray page has a Quit button. Today it cannot end the app.

## Decision

1. **A grant.** `tac.application.permissions` gains `"application.quit"`,
   granted like the window controls. Without it the call is refused.
2. **The call.** A page calls `application.quit()`. A service takes an
   `Application` value and calls `quit()`. Both return before the app ends.
3. **The same end as the host menu.** On macOS the host calls
   `NSApplication.shared.terminate(nil)`, the same selector as the host menu's
   Quit. So services and timers stop through the existing shutdown path, and
   no child process stays (the checks of KW-TIMER1 and KW-GUI1 apply).
4. **Reach.** macOS, Windows and Linux desktop hosts end the process through
   their normal close path. Web, iOS and Android: the call returns an error
   (a system ends those apps, not the app).

## Consequences

- A tray-only app can end itself from its own page.
- It makes ADR 0160 possible.
