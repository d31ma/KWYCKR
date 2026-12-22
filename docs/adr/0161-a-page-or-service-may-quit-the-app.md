# ADR 0161: A Page or a Service May Quit the App

- Status: Accepted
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

1. **A grant.** `tac.nativeCapabilities` accepts `"quit"`, next to
   `filePicker` and `loginItem`. Without it the call is refused.
2. **The call.** A JavaScript or TypeScript service asks for the resource
   with `/** @type {TacApplication} */ @Needs application;`, and a page calls
   the service, such as `<button @click="app.quit()">Quit</button>`. `quit()`
   answers `quitting`, `denied`, `unsupported`, `unavailable` or `disposed`.
   A Rust service takes an `Application` value and calls `quit()`, which
   returns `Result<(), String>`. Both return before the app ends. A tray page
   may call it, like the login item (ADR 0154); window controls stay limited
   to the main window.
3. **The same end as the host menu.** On macOS the host calls
   `NSApplication.shared.terminate(nil)`, the same selector as the host menu's
   Quit. So services and timers stop through the existing shutdown path, and
   no child process stays (the checks of KW-TIMER1 and KW-GUI1 apply).
4. **Reach.** macOS is built. On Windows and Linux the call answers
   `unsupported` (a Rust service gets an error), the build prints a note, and
   the tray menu keeps Quit, so ADR 0162 does not remove it there. Web, iOS
   and Android answer `unsupported`: a system ends those apps. Swift, C# and
   Kotlin services do not have the resource yet.

## Consequences

- A tray-only app can end itself from its own page.
- It makes ADR 0162 possible.
