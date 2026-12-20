# ADR 0154: An App May Start at Login

- Status: Accepted
- Date: 2026-12-20
- Extends: [ADR 0089](0089-native-capabilities-are-activation-owned-service-providers.md)
  (native capabilities are injected into services)
- Amends: [ADR 0097](0097-native-menu-actions-call-application-services.md)
  (no host created a login item)

## Context

A menu bar app, such as a system monitor, is useful only while it runs. People
expect a setting "Start at login". No host could do this, so such an app
needed its own native code.

## Decision

1. **One injected capability.** A page service gets a `LoginItem` field, as it
   gets a `FilePicker`. JavaScript and TypeScript use the resource
   `loginItem`. Rust, Swift, C# and Kotlin use the type `LoginItem`.
2. **A grant in the manifest.** `tac.nativeCapabilities` must list
   `loginItem`. Without it every call answers `denied`, and the host does not
   ask the operating system.
3. **Three calls.** `status()` reads the state. `register()` adds the app to
   the login items. `unregister()` removes it. Each call answers with the
   state after it, and the app asks the system each time, because the person
   can change the setting outside the app.
4. **Seven answers.** `enabled`, `disabled`, `requiresApproval` (the person
   must allow the app in System Settings), `denied`, `unsupported`,
   `unavailable` (the system did not make the change) and `disposed` (the
   page is gone).
5. **The app decides when.** The host never registers the app by itself. An
   app must ask the person first, for example with a switch.
6. **macOS only, for now.** The host uses `SMAppService.mainApp`, which macOS
   13 and later have. Windows, Linux, iOS, Android and a browser tab answer
   `unsupported`, and the build prints a note for them.
7. **Not in an application service.** A service with application lifetime
   cannot have this field, as with every other native capability.
8. **No test changes the real login items.** The host code reaches the system
   through the protocol `MacOsLoginService`. Tests give it a fake, and the
   program they run does not contain the real one.

## Consequences

- An app can offer "Start at login" on macOS with no native code.
- macOS keeps the path of the app that registered. An app should register from
  its installed place, not from a build folder.
- A page in the tray window may also use the login item, because it belongs to
  the app and not to a window.
- Windows needs a Run key for a plain app and a startup task for an MSIX
  package. Linux needs an autostart entry, or the desktop portal in a sandbox.
  Each is its own later step.
