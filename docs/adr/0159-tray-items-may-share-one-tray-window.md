# ADR 0159: Tray Items May Share One Tray Window

- Status: Accepted
- Date: 2026-12-21
- Amends: [ADR 0152](0152-a-tray-icon-may-open-a-page-in-a-small-window.md)
  (a tray window may belong to the app, not to one item) and
  [ADR 0155](0155-an-app-may-have-several-tray-items.md) (items of a list may
  point at that one window).
- Keeps: [ADR 0107](0107-a-tray-icon-is-declared-in-the-manifest.md) (the
  manifest declares every item and window).
- Needs: new manifest members in YCKR `yckr-core` (`NativeTray`,
  `NativeApplication`); KWYCKR builds the hosts after the re-pin.

## Context

A system monitor has five items in the menu bar. Each item opens the same
page. Today each item with a `window` gets its own window and its own web
page, so five items load the page five times and run five sets of page
services. A person sees one popover that moves under the clicked item.

## Decision

1. **An app-level window.** `tac.application.trayWindow` has the same members
   as an item's `window` (ADR 0152): `page`, `width`, `height`,
   `closeOnBlur`, and `material` (ADR 0160).
2. **An item says it uses it.** An item sets `"window": "shared"`. An item may
   still have its own window object, as before. `"shared"` without
   `trayWindow` stops the build. A `trayWindow` that no item uses stops the
   build too (a page nobody can open is a mistake).
3. **One page, loaded once.** The host makes one web view on the first click
   and keeps it. Page services start once.
4. **It opens under the clicked item.** A click on a second item while the
   window is open moves it under that item; a click on the same item closes
   it (as ADR 0152).
5. **The page learns which item opened it.** On each open, the host sets
   `globalThis.__kwyckrTrayItem` to the item `id` and sends the window event
   `trayopen` with `detail: { item: "<id>" }`. The page may show a different
   section per item. The value stays until the next open. Ids hold only
   letters, digits, `.`, `_` and `-` (ADR 0155), so they need no escaping.
6. **Reach.** macOS: built. Windows and Linux: tray windows are not built
   (ADR 0152); `"shared"` there gets the same build note as a `window` object.

## Other forms that were refused

- **The host shares windows with the same `page` by itself.** Two items may
  want two pages with the same route but other sizes; a hidden rule would
  surprise.

## Consequences

- One page and one set of services for any number of items.
- A page that wants per-item content reads `__kwyckrTrayItem` or listens for `trayopen`.
