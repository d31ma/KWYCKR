# ADR 0153: An Application Service Changes the Tray Item

- Status: Accepted
- Date: 2026-12-20
- Amends: [ADR 0107](0107-a-tray-icon-is-declared-in-the-manifest.md)
  (the title, the tooltip and the icon can change while the app runs)
- Keeps: a page never changes the tray (ADR 0107, point 4).

## Context

The tray icon comes from the manifest, so it was the same from start to quit.
A system monitor, a timer or a mail app must show a live value or a new state
beside the clock. ADR 0107 left room for this: "A later decision can add an
application-service provider".

## Decision

1. **One provider with three methods.** A client Rust service with the
   application lifetime takes a `TrayItem` in its constructor, as it takes
   `CurrentPageEvents`. `set_title(&str)`, `set_tooltip(&str)` and
   `set_icon(&str)` each return `Result<(), String>`. `TrayItem` holds no
   state. The host owns the one item that the manifest declares.
2. **The manifest still declares the item.** `TrayItem` changes it and never
   creates it. Without `tac.application.tray` each method returns an error that
   names the manifest member.
3. **Values are checked before they reach the host.** A title has at most 127
   UTF-8 bytes, and an empty title removes it. A tooltip has 1 to 127 bytes.
   Neither holds a control character. An icon is a PNG file in the client
   bundle, named as in the manifest; a missing file returns an error and the
   old icon stays.
4. **A page cannot call it.** The macOS bridge refuses a `tray.` call from any
   page. The Linux and Windows hosts take it only from the linked services.
5. **The host's own thread only.** The methods work where the host calls the
   service: the constructor, `#[Every]` methods and menu actions. On another
   thread they return an error.
6. **The tray exists first.** The macOS host now creates the tray and connects
   the services to the host before the application services start, so a
   constructor can set the first title. Windows and Linux keep a value that is
   set before their icon exists.
7. **Reach per target.**

   | Target | Title | Tooltip | Icon |
   | --- | --- | --- | --- |
   | macOS | beside the icon | yes | yes |
   | Linux | on a tray host that shows the Ayatana label | yes | yes |
   | Windows | returns an error: the system has no text there | yes | yes |
   | Web, iOS, Android | returns an error | returns an error | returns an error |

8. **The app's own type wins.** An app that already has a type named
   `TrayItem` keeps it.

## Consequences

- A menu bar app can show a live value with no native code.
- The list of provider types lives in the shared YCKR crate, which this
  repository pins. Until that list holds `TrayItem`, `RustHostProviders` adds
  a stand-in declaration to the source that the injection check reads.
- `#[Every]` runs only on macOS today (ADR 0151). On Windows and Linux an app
  changes the item from a menu action or from the constructor.
- ADR 0155 adds several tray items, and `set_visible` to hide and show one.
