# ADR NNNN: The Forwarder Refuses Forwarding Headers That Are Not Text

- Status: Accepted
- Date: 2026-12-21
- Works with: [ADR 0096](0096-forwarding-headers-are-untrusted-at-the-edge.md)
  (the edge layer that rewrites the forwarding headers)

## Context

`yckr --kw serve --backend` forwards API calls to a backend. Ordinary
headers pass through as raw bytes. The edge layer of ADR 0096 must rewrite
`X-Forwarded-For`, `Forwarded` and `X-Forwarded-Proto`, so it reads them as
text. A value that was not valid text was dropped, or became `http`, and the
request was still forwarded. A backend then saw a header the client did not
send, with no sign that anything changed. A backend that decides identity
from a header must be able to trust that the forwarder never does this.

## Decision

A forwarder passes header bytes unchanged, or it refuses the request itself.

- Ordinary headers stay raw: they arrive at the backend byte for byte.
- When any value of `X-Forwarded-For`, `Forwarded` or `X-Forwarded-Proto` is
  not valid UTF-8 text, the edge layer answers `400` with code `KW1378`
  before anything is forwarded, whether the peer is a trusted proxy or not.
  The message names the header and never holds its value.
- Valid UTF-8 values that are not ASCII are kept, not dropped.

## Consequences

- A client that sends such a value gets `400` from `yckr --kw` instead of a
  quietly changed request.
- Header names that are not tokens are already refused with `400` by the
  HTTP parser, before the edge layer runs.
