# ADR 0160: A Tray Window May Use the System Popover Material

- Status: Accepted
- Date: 2026-12-21
- Amends: [ADR 0152](0152-a-tray-icon-may-open-a-page-in-a-small-window.md)
  (a new `material` member on a tray window).
- Needs: the member in YCKR `NativeTrayWindow`.

## Context

A native popover blurs what is behind it (vibrancy). A tray window today is an
opaque web page, so it never looks like a native popover.

## Decision

1. **`material`** on a tray window (and on `trayWindow`, ADR 0159) is
   `"opaque"` (default) or `"popover"`. `"opaque"` keeps today's drawing: the
   web view already draws no background of its own, so the page's own CSS
   background is what a person sees.
2. **macOS.** `"popover"` puts the web view over an `NSVisualEffectView` with
   material `.popover`, blending `.behindWindow`, state `.followsWindowActiveState`.
   The web view draws no background (`drawsBackground = false`, as for every
   page, and `underPageBackgroundColor = .clear`). The material then shows
   wherever the page is transparent, also when overscrolling.
3. **The page's part.** The page sets `background: transparent` on `html` and
   `body`. Text uses system colours (`color: CanvasText` or
   `-apple-system-label`) or a `prefers-color-scheme` pair, because the
   material is light in Light mode and dark in Dark mode. A page that paints
   its own opaque background hides the material; that is allowed.
4. **Windows and Linux.** The design maps `"popover"` to Acrylic on Windows 11
   (`DWMSBT_TRANSIENTWINDOW`) and to nothing on Linux (compositors differ).
   Until a host is built, a `"popover"` window on Windows or Linux gets a
   build note naming the target, and the window is drawn opaque. This is the
   documented fall-back; it is never silent.

## Consequences

- One member gives the native popover look on macOS.
- Readability is the page's job; the ADR names the CSS it needs.
