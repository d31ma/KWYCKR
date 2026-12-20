# ADR 0155: An App May Have Several Tray Items

- Status: Accepted
- Date: 2026-12-20
- Amends: [ADR 0107](0107-a-tray-icon-is-declared-in-the-manifest.md)
  (`tac.application.tray` is one item or a list of items) and
  [ADR 0153](0153-an-application-service-changes-the-tray-item.md)
  (a `TrayItem` can mean one item of the list, and an item can be hidden).
- Keeps: the manifest declares every item, and a page never changes one.

## Context

A system monitor shows the processor, the memory and the disk as separate
items in the menu bar. The user shows or hides each one. The manifest could
declare only one item, and ADR 0153 left more items to a later decision.

## Decision

1. **One item or a list.** `tac.application.tray` keeps its name. Its value is
   one item, as before, or a list of 1 to 16 items. An app with one item
   changes nothing.
2. **Every item of a list has an `id`.** The id has 1 to 64 ASCII letters,
   digits, dots, dashes or underscores. A missing id and a repeated id stop the
   build with `YC1601`, and the message names the repeated id. A single item
   may have an id too.
3. **A service names the item.** The constructor takes one `TrayItem`, as
   before. `tray.named("processor")` returns the `TrayItem` of that item. It is
   a small value with the same methods, so a service can keep it in a field. An
   id that the manifest does not declare returns an error from each method.
   Without `named`, a `TrayItem` means the only item. When the app has several
   items, each method then returns an error that says to use `named`.
4. **`set_visible(bool)` hides and shows an item.** Every item is visible when
   the app starts. The app does not remember the choice: a service that saves
   it calls `set_visible(false)` in its constructor. A hidden item keeps its
   title, tooltip and icon, and they can change while it is hidden.
5. **Two members belong to the whole app.** `closeHidesWindow` is on when any
   item sets it to `true`. `dock` is off when any item sets it to `false`.
6. **The menus share one table.** All tray menus together have at most 32
   entries, and an entry id is used once in the app.
7. **A closed window needs a way back.** `closeHidesWindow` hides the window
   only while at least one tray item is on screen. When all items are hidden,
   closing the window ends the app.
8. **Reach per target.**

   | Target | Several items | Hide and show |
   | --- | --- | --- |
   | macOS | one status item each; the host asks for the manifest order from left to right, and macOS decides | yes |
   | Windows | one notification icon each; the system chooses the order | yes |
   | Linux | one StatusNotifierItem each; the desktop chooses the order | the item gets the status `Passive`; the desktop decides how to show that |
   | Web, iOS, Android | no tray: `set_visible` returns an error | the same error |

## Other forms that were refused

- **A name on the constructor parameter.** A service gets a value by its type
  only. A named parameter would need a new rule in the injection check for one
  provider.
- **One type per item.** It would add generated types that no source file shows.

## Consequences

- One service can drive all items, or each item can have its own service.
- On macOS the system remembers where the user moves each item, because each
  item has its own saved name.
- The order of the items is not promised. In 7 starts of a test program macOS
  used the manifest order 5 times, and swapped the first two items twice.
- On Linux the first item uses the bus connection of the app. Each further item
  opens its own connection, because every item has the same object path.
- An app that hides its last item while its window is hidden has no visible way
  back on Windows and Linux. An app must keep one item visible, or show its
  window first.
- The list of items is fixed when the app is built. A service cannot add one.
