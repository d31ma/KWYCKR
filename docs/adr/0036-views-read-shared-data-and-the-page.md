# ADR 0036: Views Read Shared Data and the Page Directly

- Status: Accepted
- Date: 2026-09-23
- Amends: [ADR 0030](0030-components-use-services.md) (a view's roots are
  no longer only the services it names)
- Preserves: bounded, compiled view expressions; services as the only home of
  behaviour; client-only Tac

## Context

A view could reach only the services that it named. So content that was only
data had to be a service. Examples are a list of questions, a footer's links
and the steps of a quickstart. The whole body of such a service was a literal,
in some language, returned from a field. The data had no behaviour to put in a
service. The service's language was simply whatever its author happened to
choose.

Services had the opposite problem with the page. A service that needed the
page's path, or needed to know whether the development server was serving the
page, read `location` or the document itself. That tied the service to a
browser. So the service could not be written in a language whose units run
outside a browser (Dart runs its units on the VM). It also could not reach the
page as WebAssembly (ADR 0035).

## Decision

- Every view has two built-in roots.
  - `data.<name>` is `client/shared/data/<name>.json`. The runtime loads it
    once per page as a JSON module, relative to the runtime. So it resolves
    the same way on the web and in a native web view.
  - `page.path` is the page's own path without a trailing slash.
    `page.development` is true while `ty preview` serves the page. The preview
    server marks the document it serves. A built document never carries the
    mark.
- When a view reads `data.<name>` and no file exists for it, the build fails
  with KW1311. A view can reach only files whose stems are identifiers.
- No service may be addressed as `data` or `page`. Discovery refuses
  `DataService` and `PageService`.
- A view passes either root to a service as a property, for example
  `<docs-pager :path="page.path" :docs="data.docs" />`. The service reads it
  through `RequiredArgsConstructor` like any other property.

## Consequences

- Content lives in `client/shared/data` as JSON. These are the same files
  that a JavaScript service already imported. A view reads them without a
  service.
- Some services needed the browser only to learn where they were. Such a
  service becomes pure logic over its properties. So it can be written in any
  browser language and unit-tested without a document.
- A page module or component that used `data` or `page` as its own name now
  reads the built-in root instead.
- Suppose a data file is removed but its route does not change. An
  incremental build that reuses the route does not revalidate it. A full build
  reports it.

## Amendment (2026-10-11): a Go member read in the wrong case fails the build

A Go service reaches views under its exported names with only the first letter
lowered (ADR 0045), so `OAuthNotice` is `oAuthNotice`, as in C#. A view that
wrote `settings.oauthNotice` built, and the page rendered nothing in its place:
the browser looks members up by exact name.

### Decision

- After a view is encoded, the build reads every member that it names on a
  service, in braces, `:` attributes, event calls and assignments.
- When that service runs on the page as Go WebAssembly, the build reads its
  exposed member names from the Go source, the same names its member table
  uses. A member that is not one of them but equals one when ASCII case is
  ignored fails with KW1311, at the view that names it: `The view reads
  settings.oauthNotice, but oauthNotice is not a member of SettingsService;
  did you mean oAuthNotice?`
- Each component view is checked once, at its own file. A nested component's
  view is not checked again as part of its parent.

### Consequences

- The naming rule does not change, so no existing member is renamed.
- The check reports only near misses. A member name that matches nothing,
  in any case, is not reported, because a view may also read names that the
  Go source does not declare.
- Other languages are not checked yet. C# uses the same first-letter rule but
  its member names are read in a later build step.

## Amendment (2026-12-19): a view word that does not exist fails the build

A view that read a name nobody declares still built, and the page showed blank
text in its place. Examples are `{monitor.nosuch}`, `{Math.round(drive.used)}`
and `{drive.usedPercent}` for a Rust model field `used_percent`. This
amendment replaces the last two consequences of the amendment above: names
that match nothing are now reported, and other languages are now checked.

### Decision

- One naming rule holds in every language. A view writes a service member in
  camel case, and a model field exactly as its JSON name. Nothing is renamed,
  because the JSON name of a model also travels to the server, to events and
  to saved data. The other spelling fails the build.
- The page names a Go model field by its `json` tag. Without a tag, only the
  first letter is lowered, so `AuthorName` is `authorName`.
- The build follows the type of each expression in a view: service members,
  method results, model fields, list items, loop names and the properties that
  a parent passes to a component.
- A name that does not exist fails with KW1311, at the word in the view. The
  message starts with the view file and the line. The help gives the nearest
  known name, or the list of known names.
- A capitalised name that is not in scope, such as `Math`, and a call of a
  bare name that is not in scope, such as `parseInt(x)`, fail the same way. A
  view has no browser globals.
- What the build knows depends on the language of the service.

| Language | What the build refuses |
|---|---|
| Rust, Go | Every service member and every model field that is not declared |
| C#, F#, Java, Kotlin, Swift, Dart, Python, Ruby, Lua, C++ | A service member whose word the service file does not contain, when the class has no base class |
| JavaScript, TypeScript | Nothing, because a script can add members while it runs |

### Consequences

- A view with a wrong name used to show blank text. Now it stops the build.
- A component is checked with the types that each parent passes. A component
  exported for other pages has open properties, so a name that it does not
  know is accepted there.
- A lower-case name that is not called, such as `{montior}`, still shows blank
  text, because an optional property that no parent passes looks the same.
- JavaScript members of a value, such as `price.toFixed(2)` and
  `items.length`, still work and are not checked.
- The digest of a service now covers `client/models`, so an incremental build
  checks the views again after a model changes.
