# ADR 0157: A Tray Title May Have Coloured Runs and a Fixed Width

- Status: Accepted
- Date: 2026-12-21
- Amends: [ADR 0153](0153-an-application-service-changes-the-tray-item.md)
  (`TrayItem` gains `set_title_runs` and `set_title_width`).

## Context

ADR 0153 lets an application service change the tray title with plain text.
A menu bar meter often wants to colour part of the title: a percent turns
yellow when it is high and red when it is very high, and short marks such as
arrows have their own colour. A meter title also changes length all the time.
When `1%` becomes `100%`, every item to its left moves. Real menu bar meters
fix the width of each item to its widest value.

## Decision

1. **`TrayItem::set_title_runs(&[(colour, text)])`.** A service sets the title
   as a list of runs. Each run is a colour name and a text. The host joins the
   texts into one title. A screen reader hears the joined text.
2. **A fixed set of colours.** A colour is one of `default`, `yellow`, `red`,
   `blue`, `purple`, `orange`, `green` and `secondary`. On macOS they map to
   the system colours (`NSColor.systemYellow` and the others, and
   `secondaryLabelColor`); `default` sets no colour, so the menu bar draws the
   text as it draws every other item. There are no free RGB values: menu bar
   text must follow the system look in light mode, dark mode, a tinted menu
   bar and with higher contrast, and the system colours already do that.
3. **Checks before the host.** A title has 1 to 16 runs. A run text is never
   empty. The joined text follows the rules of a plain title (at most 127
   UTF-8 bytes, no control characters). A wrong colour name returns an error
   that lists the allowed names. Nothing wrong reaches the host.
4. **Monospaced digits.** The macOS host already draws tray titles with the
   menu bar font with monospaced digits. Runs keep that font, so digits do not
   move. No call is needed.
5. **`TrayItem::set_title_width(sample)`.** The host fixes the item width to
   the width of the sample text, drawn as a title beside the item's icon. A
   longer or shorter title then keeps that width. An empty sample lets the
   width follow the title again. The sample follows the rules of a plain
   title. A service may change it at any time, for example when the number of
   cores is known.
6. **A manifest member waits for YCKR.** A `titleWidth` sample in the
   manifest's tray item would let the width be right before the first title.
   The tray item's manifest type lives in the YCKR crate and refuses unknown
   members, so that member needs a YCKR change first. Until then a constructor
   calls `set_title_width`; the macOS host creates the tray before the
   services start (ADR 0153), so the first frame already has the width.
7. **Reach per target.**

   | Target | Runs | Width |
   | --- | --- | --- |
   | macOS | coloured runs | fixed from the sample |
   | Linux | plain-text fall-back: the joined text becomes the Ayatana label | the sample becomes the Ayatana label guide |
   | Windows | returns the same error as `set_title`: the system has no text there | returns that error |
   | Web, iOS, Android | returns an error | returns an error |

   The Linux fall-back is documented, not silent: the StatusNotifierItem label
   has no colour.
8. **Rust services only.** Like the rest of `TrayItem`, the calls are made from
   Rust application services. A page cannot call them (ADR 0153 point 4).

## Consequences

- A meter app can show coloured, steady titles with no native code.
- Two new host calls, `tray.runs` and `tray.width`, go through the same tray
  path as `tray.title`.
- A later YCKR change can add the `titleWidth` manifest member; the host part
  of this ADR stays the same.
