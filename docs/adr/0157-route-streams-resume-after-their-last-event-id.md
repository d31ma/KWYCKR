# ADR 0157: Route Streams Resume After Their Last Event Id

- Status: Accepted
- Date: 2026-12-21
- Changes: how `application-events.js` reconnects a `@StreamRoute` stream.

## Context

KYCKR now follows a reconnect contract for server-sent events. Every event
has `id: <n>`. The server sends `retry:` first. At the route deadline or a
connection limit it closes the stream cleanly, with no `end` and no `error`
event. A whole-number `Last-Event-ID` header, or the query value
`lastEventId`, makes the next ids start after that number. The header wins
when both are present. A bad value gets `400`. `event: end` means the
handler finished early.

The client helper closed the `EventSource` on every error and opened a new
one with its own backoff. So the browser never reconnected by itself,
`retry:` did nothing, and no id was sent. After each reconnect the stream
started again from its first event.

## Decision

1. **A clean close is left to the browser.** When the error is a plain
   event (no `data`) and the `EventSource` is CONNECTING, the helper does
   nothing. The browser reconnects after the server's `retry:` delay and
   sends `Last-Event-ID` itself.
2. **The helper's own reconnects send the last id as `lastEventId`.** These
   are the backoff after a server `event: error` or a refused connection,
   the 60-second silence timer, and coming back online or visible. The
   value is added with `?` or `&` to the stream address.
3. **Only whole numbers are kept.** An id must be 1 to 20 digits. Any other
   id is ignored, so it is never sent. The id is kept as text, so large ids
   keep every digit. It is never put into the page.
4. **No repeat, no gap.** An event whose id is at or below the last id is
   not delivered again. The server starts after the last id, so no event is
   skipped.
5. **A new stream starts clean.** `event: end` and a query change to a new
   address clear the last id. `event: end` still stops reconnecting.
6. **A refused connection drops the id once.** The browser does not show the
   status code, so the helper treats an `EventSource` that is CLOSED after
   an error as refused. If it had an id, it clears the id, tells the page
   through the existing `failed` path, and reconnects from the start with
   the normal backoff. A server `400` for a bad id is handled this way.
7. **A server without ids works as before.** No id means no query value.
   Topic streams keep `?position=`.

## Consequences

- Long streams survive the route deadline without lost or repeated events.
- The browser's own reconnects do not count against a declared number of
  tries; a successful open already resets the count.
- A refused connection for another reason, such as `503`, also drops the id
  once. The stream then starts from its first event, and the page is told.
- Every client language reaches streams through this one helper, so the
  change covers them all. The helper grows by 465 bytes (19,910 to 20,375,
  under its 20,480-byte budget).
