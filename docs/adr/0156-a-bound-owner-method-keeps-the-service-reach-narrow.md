# ADR 0156: A Bound Owner Method Keeps the Service Reach Narrow

- Status: Accepted
- Date: 2026-12-21
- Keeps: a service whose `this` leaves the class still reaches every service.

## Context

A route loads the services its page uses and the services they need. To find
what a JavaScript or TypeScript service needs, the build reads the names in
its source. When `this` leaves the class, outside code could read or write any
field, so the build keeps every service. This is safe, but it is wide.

The rule already allowed `this.name.bind(this)`, `.call(this)` and
`.apply(this)`. It did not allow the same call through a local name, as in
`[this.first, this.second].map((way) => way.bind(this))`. That one line made a
route load every service, and the only sign was a larger route budget number
(KW1337).

## Decision

1. **A local name that only holds an owner member may bind `this`.** The name
   counts as an owner member when every place that declares it is one of:
   - `const name = this.member;` (the whole value is a chain on `this`), or
   - the parameter of `.map`, `.forEach`, `.filter`, `.some`, `.every`,
     `.find` or `.flatMap` on an array literal whose items are all chains on
     `this`, as in `[this.first, this.second].map((way) => ...)`;

   and every other use of the name is `name.bind(this ...)`,
   `name.call(this ...)` or `name.apply(this ...)`. Anything else, such as a
   second assignment, `||`, another parameter or an array with outside items,
   keeps the wide rule.
2. **Every `this` that still leaves the class is named in a build note.** The
   note gives the file, the line, the source line, the number of services a
   page that uses the service loads, and how many of them the service does not
   name. The build does not fail: the page still works, and the note tells
   the author where the size comes from.

## Consequences

- The narrow rule never drops a service that a page needs: when the build
  cannot prove the local name holds an owner member, it keeps every service.
- A build may print more notes for apps that pass `this` out today. Each note
  names one line to change.
