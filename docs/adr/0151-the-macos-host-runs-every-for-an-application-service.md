# ADR 0151: The macOS Host Runs Every for an Application Service

- Status: Accepted
- Date: 2026-12-19
- Amends: [ADR 0120](0120-a-socket-service-hears-open-and-close-and-a-tac-service-runs-every.md)
  (`Every` in a service that is linked into an app)
- Relates to: [ADR 0097](0097-native-menu-actions-call-application-services.md)
  (the host calls an application service with no page open)

## Context

The page runs the `Every` methods of the services that run in it. A service
that is linked into a native app got no timer, and the build said nothing. A
menu bar app needs a timer that goes on while its window is closed, which a
page cannot give: the page skips its runs while it is hidden.

## Decision

- On macOS, the host runs the `Every` methods of a Rust service with
  application lifetime. The generated Rust source lists each timer with its
  name, its interval and its call, and the host makes one system timer for
  each.
- The timers start after the application services have started and before the
  window opens. The first run is one interval later. A hidden or closed window
  changes nothing. At quit the timers stop before the services do.
- While an app has such timers, the host holds a process activity, because
  macOS slows the timers of an app that shows no window. The Mac may still go
  to sleep. Runs missed in sleep are not made up.
- A run is a call on the main thread, like a menu action. Runs never overlap.
  When a run takes longer than the interval, the missed runs are skipped. A run
  is also skipped while the host handles a page call or a menu action. The host
  cannot stop a slow run, so a slow method holds up the window.
- A run that panics or returns `Err` writes `timer.failed` and the name of the
  method to the app's log, once until the method succeeds again. The error text
  is not written, because it may hold personal data. The timer goes on.
- The method takes only `&self` and is not `async`. Any other shape in an
  application service stops the build with `KW1406`.
- Every other linked service still gets no timer: a linked service with page
  lifetime on every target, and an application service on Windows, Linux, iOS
  and Android. The build prints a note that names each such method.

## Consequences

- An application service publishes a model with `CurrentPageEvents` from its
  timer, and an open page shows the new values. With no page open, the event
  has no recipient and the service keeps its state.
- The generated Rust source is the same on every target, so another host needs
  only its own timers.
- Tested by `rust_service_timers_tests` (a compiled service, and a compiled
  macOS host loop with no window) and `native_timer_note_tests`.
