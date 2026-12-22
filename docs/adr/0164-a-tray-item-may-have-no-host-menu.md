# ADR 0164: A Tray Item May Have No Host Menu

- Status: Accepted
- Date: 2026-12-21
- Amends: [ADR 0107](0107-a-tray-icon-is-declared-in-the-manifest.md) (the
  host menu with Open and Quit may be turned off).
- Needs: [ADR 0163](0163-a-page-or-service-may-quit-the-app.md) and a
  `menu` member in YCKR `NativeTray`.

## Context

A native menu bar app often has no right-click menu: the popover has all
actions. ADR 0107 always adds Open and Quit, so a person can always end an app.

## Decision

1. **`"menu": false`** on a tray item removes the host menu (and its
   right-click and accessibility "Show menu" action).
2. **Only with a way out.** The build stops (`YC1601`) unless
   `tac.nativeCapabilities` grants `quit` (ADR 0163) and the item opens a tray
   window (its own or the shared one). The message says to grant `quit` and
   put a Quit control in the page.
3. **Declared entries.** An item with `menu: false` may not declare `items`.
4. **Reach.** macOS built. Windows and Linux: a build note; the menu stays
   there until their hosts are built.

## Consequences

- The tray item looks like a native one on right click.
- The person's way out moves into the page; the build makes sure it exists.
