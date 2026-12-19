# ADR 0152: A Tray Icon May Open a Page in a Small Window

- Status: Accepted
- Date: 2026-12-19
- Amends: [ADR 0107](0107-a-tray-icon-is-declared-in-the-manifest.md)
  (what a click on the tray icon does)
- Keeps: no page call opens, moves or closes this window (ADR 0107, point 4).

## Context

A system monitor or a timer often shows its page in a small window under its
menu bar icon. The window closes when the user clicks elsewhere. A tray icon
could only show a menu and open the main window, so such an app could not be
built.

## Decision

1. **One optional manifest member.** `tac.application.tray.window` has `page`
   (a route without variables), `width` (360), `height` (480) and
   `closeOnBlur` (true). Each edge is 64 to 4096. A wrong value, an unknown
   member, or a page that the app does not have stops the build with code
   1601.
2. **A click opens the window, a right click opens the menu.** This is true
   only when `window` is declared. Control-click also opens the menu. The menu
   keeps Open and Quit, so the app can always be stopped.
3. **The page stays loaded.** It loads at the first click. Closing the window
   hides the page, and the next click shows the same page again.
4. **Each page has its own service owners.** Until now a page change disposed
   every service owner of the app. While the small page is loaded, the host
   disposes only the owners of the page that changed. Services of one route
   are shared when both windows show that route.
5. **The small page has fewer rights.** Window controls, the file picker and
   native views answer only the main window.
6. **Reach per target.** macOS shows the window in a popover under the status
   item. Windows and Linux do not show it yet: their click keeps opening the
   main window, and the build prints a note. iOS and Android refuse the tray.

## Consequences

- A menu bar app can show its page under its icon with no native code.
- A second loaded page uses more memory, from the first click until Quit.
- Linux will need a fallback when it is built: on Wayland an app cannot choose
  the place of its own window.
