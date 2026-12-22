# ADR 0159: File Answers May Opt In to Same-Origin Frames

- Status: Accepted
- Date: 2026-12-21

## Context

The page server adds `X-Frame-Options: DENY` and a policy with
`frame-ancestors 'none'` to every answer that does not set them. An app
that shows a stored file (for example a PDF) in a frame on its own page
cannot do it: the browser refuses the frame.

## Decision

- The default does not change. Every answer refuses all frames.
- An app lists `@FileAnswer` names in `client/manifest.json`:

  ```json
  { "tac": { "frames": { "files": ["documents"] } } }
  ```

  Every manifest setting sits under `tac` today, so this one does too; a
  later rename of the manifest settings moves it with the rest.

- The page server frames an answer only when all of these hold:
  1. it forwarded the request to the backend;
  2. the matched route method has `@FileAnswer('<name>')` and the name is
     listed;
  3. the answer says `Content-Disposition: inline`;
  4. the backend set no `X-Frame-Options` other than `SAMEORIGIN`, and no
     `frame-ancestors` rule. A backend value is never made weaker.
- A framed answer gets `X-Frame-Options: SAMEORIGIN` and
  `frame-ancestors 'self'`. The rest of the policy stays as it was. There is
  no host list and no wildcard. Pages, other backend answers, sockets and
  event streams keep `DENY` and `'none'`.
- `X-Content-Type-Options: nosniff` stays on file answers.
- The policy on pages already allows `frame-src 'self'` through
  `default-src 'self'`, so the app sets nothing on its page.
- `Content-Security-Policy: sandbox` is not added to framed answers. In
  headless Chromium and Firefox a framed image still shows with `sandbox`,
  but neither shows a PDF in a frame at all, so no test can prove that
  `sandbox` keeps a PDF preview working; Chromium is known to block its PDF
  viewer in a sandboxed document (not measured here). The backend already sandboxes active types
  (HTML, SVG, XML, scripts) and sends them as attachments, which are never
  framed. A backend policy such as `sandbox` is kept, with
  `frame-ancestors 'self'` added.

## Consequences

- The setting is safe only for passive types: PDF, images, media and plain
  text. The backend must serve active types as attachments.
- A route without `@FileAnswer` can never be framed.
