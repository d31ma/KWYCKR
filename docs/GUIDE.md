# KWYCKR Guide

This is the long guide to KWYCKR. For a short introduction, read the
[README](../README.md) first.

In this guide, "the framework" means the frontend (`kwyckr`) and the backend
(`kyckr`) together. The **Client** is the view and interaction layer. The
**Server** is the route and handler layer. The launcher `yckr` starts both:
`yckr --kw` runs the Client commands and `yckr --k` runs the Server commands.
If you built only `kwyckr`, write `kwyckr` where this guide says `yckr --kw`.

> [!NOTE]
> Some names in the commands, files and environment variables are older than
> the name KWYCKR. They are correct: the program still uses them.

## Main ideas

- HTML is the only view language that application code uses.
- Files and directories define routes, components, handlers, and middleware.
- Client templates support bounded expressions, conditionals, loops,
  components, and slots. The browser renders them. The Client has no
  server-side rendering (SSR) mode. The build writes the fixed text of each
  page into a `noscript` part for readers without scripts; see
  [Text for readers without scripts](#text-for-readers-without-scripts).
- Server handlers return an HTTP status, headers, and a body. The framework does not
  render Server templates. It does not run handlers during a build.
- A Client service can be written in 14 languages: JavaScript, TypeScript, Dart,
  Rust, C#, F#, Go, Swift, Kotlin, Java, Ruby, Lua, Python and C++. In the
  browser, JavaScript and TypeScript run as they are. Ruby, Lua and Python
  run on a WebAssembly runtime (mruby, Lua 5.4 and Pyodide), and the others
  compile to WebAssembly (Dart, Kotlin and Java to WasmGC, C++ with
  Emscripten). Lua, Python and C++ work with limits. A native app can run Rust
  on every target, Swift on macOS and iOS, Kotlin on Android and C# on
  Windows natively instead. `yckr --kw doctor` lists the tools each language
  needs.
  [Which languages can I use?](https://kw.yckr.dev/docs/service-languages)
  gives what each language can do.
- Content that is only data lives in `client/shared/data`. A view reads it as
  `data.<name>`.
- The Server runs 15 languages: JavaScript, TypeScript, Python, Java, Groovy,
  C#, F#, Kotlin, PHP, Rust, Dart, Go, Ruby, Lua and C++. `yckr --kw init` and
  `yckr --kw add` offer every one of them except C++. Routes are annotated
  controllers.
  Go annotations are comments such as `// @Service` (ADR 0050), Ruby
  annotations are comment lines such as `#[Service]` (ADR 0054), F#
  annotations are F# attributes such as `[<Service>]` (ADR 0073), Lua
  annotations are comment lines such as `-- @Service` above a class table
  (ADR 0085), and C++ annotations are attributes such as
  `class [[Service]] OrderService` (ADR 0099). Programs in other languages
  can still be called through an explicit `relay(command, request)` call.
- One project produces deterministic web and native artifacts. Deterministic
  means the same input always gives the same output.
- The framework sets explicit limits on generated output, child processes, input
  sizes, build hooks, and native fallback boundaries.
- Public manifests, schemas, diagnostics, and handler envelopes are versioned
  contracts. They live in YCKR's
  [api/](https://github.com/d31ma/YCKR/tree/develop/api).

## Quick start

### Install a release

The steps here install the latest release. Its program is one binary, `kwyckr`.
To use the current code, [build from source](#build-from-source).

On macOS or Linux (x64 or arm64), run:

```sh
curl -fsSL https://github.com/d31ma/KWYCKR/releases/latest/download/install.sh | sh
```

On Windows (x64 or arm64), run this in PowerShell:

```powershell
irm https://github.com/d31ma/KWYCKR/releases/latest/download/install.ps1 | iex
```

Each installer does these steps:

1. It downloads the `kwyckr` binary for your system from the latest release, or
   from the folder that `KWYCKR_BASE_URL` names.
2. It checks the binary against the `.sha256` file beside it in the release.
   If the checksum is missing or wrong, it stops and installs nothing.
3. It installs `kwyckr` and replaces an older `kwyckr` safely:
   - macOS and Linux: into `/usr/local/bin` if you can write there, otherwise
     into `~/.local/bin`. If that folder is not on your `PATH`, the installer
     tells you the line to add.
   - Windows: into `%LOCALAPPDATA%\Kwyckr`, which it adds to your user
     `PATH`. Open a new terminal afterwards.

Two environment variables change the defaults:

| Variable | What it changes |
|---|---|
| `KWYCKR_INSTALL_DIR` | The folder that receives `kwyckr`. |
| `KWYCKR_BASE_URL` | Where the installer downloads the binary and its `.sha256` file from. |

### Install a specific release, or roll back

To install one release instead of the latest, point `KWYCKR_BASE_URL` at that
release's download folder. Set it on `sh`, not on `curl`, and leave off the
trailing slash. Put the release's version in place of `<version>`:

```sh
curl -fsSL https://github.com/d31ma/KWYCKR/releases/download/v<version>/install.sh \
  | KWYCKR_BASE_URL=https://github.com/d31ma/KWYCKR/releases/download/v<version> sh
```

```powershell
$env:KWYCKR_BASE_URL = 'https://github.com/d31ma/KWYCKR/releases/download/v<version>'
irm https://github.com/d31ma/KWYCKR/releases/download/v<version>/install.ps1 | iex
```

A release from before the rename has another program name and other setting
names. To install one, follow the steps in the guide of that release:
`https://github.com/d31ma/KWYCKR/blob/v<version>/docs/GUIDE.md`.

The installer checks the binary against its `.sha256` file in that release, and
replaces the installed `kwyckr`.

Rolling back the program alone is not enough after a project was migrated. An
older program does not read the new layout: 26.36.01 ignores
`server/controllers/`, for example, and serves the page instead of the
controller, without an error. Restore the project's sources from before
`yckr --kw migrate fix --write` together with the older program. See
[Rollback after a migration](#rollback-after-a-migration) for the rest of a
coordinated restore.

Before each release, the
[lifecycle drill](RELEASE_ENGINEERING.md#lifecycle-drill) installs the
previous release, upgrades and migrates a sample app, and rolls back to the
previous release this way.

### Build from source

The rewrite also builds from source with stable Rust 1.97.1:

```sh
cargo build --release --locked -p kwyckr-cli --bin kwyckr
./target/release/kwyckr init hello --name "Hello"
cd hello
../target/release/kwyckr preview
```

This repository builds only the frontend, `kwyckr`. The backend is KYCKR's
`kyckr`, and the launcher `yckr` starts both for a project with a server.

`yckr --kw --k preview` is the development server. It builds the app, watches
the sources and runs the Server. Open the address it prints: a project with a
server listens on the port in `server/application.json`, which
`yckr --kw init` sets to `8080`, and a client-only project on `3000`. The
generated project has an HTML page at `client/pages/view.html`. The compiler
produces a render plan for it. The external Client runtime uses that plan to
build the page's DOM in the browser.

Build the release output, then serve it:

```sh
yckr --kw bundle
yckr --k serve --production --key-file <file>
yckr --kw start --backend <url> --key-file <file>
```

The build writes the web bundle to `dist/web/`. `yckr --k serve --production`
runs the Server, and `yckr --kw start` serves that bundle and connects to the
Server. They never build, watch or restart themselves, so they are the commands
for a deployed server. `yckr --kw preview --static` serves an existing bundle
without the Server on `127.0.0.1:3000`.

`yckr --kw --k preview` and `yckr --kw --k serve` start fast. When the output
folder already holds a build, they serve it at once and rebuild in the
background. After a restart, an open page reloads only when the new build
differs from the one that the page shows, or when the page shows a problem or a
notice. Each build prints how long every phase took. The WebAssembly languages
build in parallel:
`yckr --kw bundle --jobs <n>` sets how many toolchains run at once (the default
is a third of the CPU cores, from 1 to 4). The development server builds C#
services without the slow native relink; `yckr --kw bundle` keeps the release
settings. For a preview that runs for a long time, use a release build
(`cargo build --release --locked -p kwyckr-cli --bin kwyckr`).

A watching `kwyckr preview` or `kwyckr serve` notices when the `kwyckr` file on
disk changes, for example after `cargo build`. Open pages show "yckr was
updated on disk. Restarting the preview…", the server restarts itself with the
new `kwyckr` and the same arguments, and the pages reload. If the new `kwyckr`
does not start, the old server keeps running and the pages say why; it tries
again when `kwyckr` changes once more. `--no-self-restart` keeps the old
`kwyckr` running.

## Project shape

```text
client/
  manifest.json
  pages/
    view.html
  components/
    product-card/
      view.html
      view.css
  services/
    CatalogService.js
  remotes/
  stores/
  setups/
  entities/
  delegates/
  shared/
    assets/
    data/
    scripts/
    styles/
  models/
  tests/
server/
  application.json
  controllers/
    ProductsController.js
  services/
  stores/
  remotes/
  delegates/
  models/
  workers/
    cleanup.py
  tests/
middleware.js
.yckrrc
```

Some files in this tree have a special role:

- `client/manifest.json` is the web app manifest and the whole Client
  configuration (ADR 0052). Its `tac` member holds the public Client settings
  and the framework's own settings: `origin`, `application`, `scripts`,
  `blockingScripts`, `styles`, `cache`, `metadata`, `html` and `sitemap`.
- `server/application.json` holds the Server settings that are not secret. It
  has no root key. Secrets go in the ignored `.env` file.
- `.yckrrc` holds only worker intervals.
- `middleware.<ext>` at the project root is the root middleware, in any Server
  language.

A project needs only the files it uses. A client-only, server-only, or
full-stack project is valid.

## Client views

A `client/pages/view.html` file defines a page. Nested directories define URL
paths. A directory whose name begins with `_` defines a dynamic segment.

A page only combines components. Its `view.html` contains component tags,
nested as needed, plus whitespace and comments. A page directory contains only
that file. Everything a page shows lives in a component under
`client/components/<name>/`. There, `view.html` is the view and `view.css` is
the optional style.

- Markup, a script, or a stylesheet beside a page fails with `YC1309` or `KW1309`. The
  error names the component to move it into.
- Behaviour is a service in `client/services/`. A script beside a component
  view fails with `KW1310`. The error names the service file to move it into.
- A public method of a service or a controller only coordinates. A decision,
  a loop or `try` in it fails with `YC1314`; it moves into a private method
  that holds at most one of them (ADR 0063).
- A block of code that repeats (100 tokens over 10 lines, even with other
  names) fails with `YC1315`. It moves into a static method of a utility
  class in `client/shared/utils/` (Client) or `server/utils/` (Server)
  (ADR 0064).
- Dependencies point down: a loop of classes that need each other, a store
  that needs a service, or any class that needs a controller fails with
  `YC1327` (ADR 0069).
- Names are plain English: a clipped word such as `usr` or `cfg` fails with
  `YC1328`, and the help names the whole word.
- A method takes at most 4 parameters and a class needs at most 5 other
  classes (`YC1329`).
- A text or number written twice, or a number in a condition, needs a name:
  a class constant (`YC1330`).

For example, the page `client/pages/view.html` combines two components:

```html
<site-shell>
  <catalog-grid />
</site-shell>
```

The component view `client/components/catalog/grid/view.html` lists the
products:

```html
<main>
  <h1>Catalog</h1>
  <loop :for="product of catalog.products"><product-card :name="product.name" /></loop>
</main>
```

The service `client/services/CatalogService.js` holds the products:

```javascript
@Service
export default class CatalogService {
  products = [{ name: 'Anvil' }, { name: 'Bellows' }]
}
```

`client/manifest.json` declares site-wide scripts and stylesheets once, in
`tac.scripts` and `tac.styles`. The build links them into every document.
Each script in `tac.scripts` is a deferred module. A script that must run
before the first paint, such as one that applies a saved theme, goes in
`tac.blockingScripts`: the build links it as a classic script before the Client
runtime. Files under `client/shared/` are published at stable
`/shared/...` URLs. Limits apply to the number of files and to their bytes.
The framework rejects symlinks and anything that is not a regular file.

### Expressions and control flow

Text can include (interpolate) bounded expressions in braces. Braces work
only in text: an attribute takes a value through a `:` name, and the build
refuses braces in a plain attribute with `KW1313`.

```html
<h1>{title}</h1>
<p :class="'status-' + state">{message}</p>
```

Structural control tags are compiler syntax. The compiler resolves them before
output. A browser or native renderer never receives them as unknown elements.

```html
<logic :if="products.length > 0">
  <ul>
    <loop :for="product of products">
      <li>{product.name}</li>
    </loop>
  </ul>
</logic>
<logic else>
  <p>No products yet.</p>
</logic>
```

`logic` and `loop` are the only conditional and iteration tags. The old
`<if>`, `<else>` and `<for>` elements were removed (KW1367); run
`yckr --kw migrate fix --write` to rewrite them. Counted loops also work: `<loop :for="let i = 0; i < 3; i++">{i}</loop>`. The compiler validates
comparisons, step direction, and iteration limits. See
[the client runtime migration guide](CLIENT_RUNTIME_MIGRATION.md).

### Components, services, slots, and browser mounting

A directory under `client/components/` defines a Client component. It has a
`view.html` view and an optional `view.css` style. The build resolves component
tags. A component tag can receive static props or bounded expression props.
Slots are scoped. Cycles fail before publication.

Behaviour is a service (ADR 0030; ADR means architecture decision record). A
service is one class in `client/services/<Name>Service.<ext>`:

- The class name is exactly the file name without its extension.
- The class has the `@Service` annotation and is the default export.
- The extension is one of `js`, `ts`, `dart`, `rs`, `cs`, `fs`, `go`,
  `swift`, `kt`, `java`, `rb`, `lua`, `py` or `hpp` (C++). Every one of them
  runs in the browser.
- `rs` (every native target), `swift` (macOS and iOS), `kt` (Android) and
  `cs` (Windows) also run natively in a native app. There they compile into
  the host instead of into WebAssembly. When a service has both, the platform
  language wins over Rust.

A `view.js`, `view.ts` or native `view.*` file beside a component view fails
with `KW1310`. `yckr --kw doctor` reports the toolchains you need.

A view refers to a service by its instance name. The instance name is the
class name without the `Service` suffix, with a lowercase first letter. For
example, `BasketService` is `basket`, and `UserListService` is `userList`. An
event handler or an assignment names either a bare handler or one
`service.member`.

The component view `client/components/basket/panel/view.html` uses the
`basket` service:

```html
<input on:input="basket.query = $event.target.value" />
<button on:click="basket.add()">Add</button>
<output>Count: {basket.count}</output>
```

The service is in `client/services/BasketService.js`:

```javascript
@Service
export default class BasketService {
  count = 0
  query = ''

  @OnStart
  initialize() {}

  add() { this.count += 1 }
}
```

A JavaScript or TypeScript method that an `on:` binding calls receives the
browser event first, and then the arguments that you write in the view. For
example, the view passes one argument, and the method has two parameters:

```html
<button on:click="basket.remove(item.id)">Remove</button>
```

```javascript
remove(event, id) { this.items = this.items.filter((item) => item.id !== id) }
```

A method in any other language receives only the arguments that you write. In
Python, the same method is `def remove(self, id: str) -> None:`.

By default, a service is a page singleton:

- The framework constructs it when the first component that names it renders.
- The framework initialises it once, when that component activates.
- Every component that names it shares it.
- The framework disposes it when the user leaves the page.

`@Lifetime({"value":"prototype"})` gives each component instance its own service
instead. The framework constructs it with that instance's properties and disposes it
with that instance.

A service's collaborators live in `client/remotes/`, `client/stores/`,
`client/setups/`, `client/entities/` and `client/delegates/`.
A `@Needs` field named after a collaborator receives it, as it does for a
service on the Server (ADR 0038). The Server uses exactly the same folders:
`server/services/`, `server/remotes/`, `server/stores/`, `server/setups/`,
`server/entities/`, `server/delegates/`. Every route shares them (ADR 0031).
The older `clients/` folder still works in both realms. New apps use `remotes/`
for outbound HTTP, socket and gateway classes. Annotations and class names do
not change. See [the migration guide](REMOTES_MIGRATION.md).


Data types without a role live in `client/models/` or `server/models/`: in
TypeScript, Rust, C#, F#, Dart and Kotlin in both realms, Swift in the client,
and Java, Python and PHP in the server. A models file holds data, not
behavior. Other files import a model in their language's usual way, for
example `import type { X } from '/models/X.ts'`, `use crate::models::X;` or
`from models import X`. The framework adds the models files of a language to
every program it builds in that language, and never routes or ships a models
file on its own (ADR 0041, ADR 0043).

Views belong entirely to the Client. Component mounting can be scheduled as
`load`, `idle`, `visible`, `interaction`, or `never`. A component that names a
service defaults to `load`. A mount policy on a component that names no
service fails with `KW1405`. The legacy `hydrate=` attribute is still accepted
as another name for mount scheduling. It does not enable SSR.

```html
<basket-panel mount="interaction"></basket-panel>
```

A service declares what it needs. It does not receive a runtime object:

- A `@Needs` field named `view`, `lifecycle`, `taskScheduler` or
  `resourceLoader` receives the owner's object of that kind.
  These are the names Spring uses.
- `@OnStart` runs once the owner's DOM exists.
- `@OnStop` runs on disposal.
- To publish an event, a class declares an uninitialised
  `applicationEventPublisher` field and calls `publishEvent(model)` with a
  value of a model type. The model's type name is the event name (ADR 0055).
- `@OnEvent` (or `@OnEvent({"condition":...})`) receives one payload of the
  model type of its parameter.
  `@Order(n)` sets the order of listeners. `@InBackground` can defer a listener.
- A field marked `@SessionState` persists per browser tab. A field marked
  `@LocalState` persists across sessions.
  Neither is secure storage.

There is no `this.tac` object and no implicit `mount()` hook. See
[application events and lifecycle](APPLICATION_EVENTS.md) and
[the API and migration guide](CLIENT_RUNTIME_MIGRATION.md) for cache
privacy rules, bounds, cleanup, and native asynchronous calls.

State belongs to a service, never to a page or a component view. Loop bindings
and the properties a parent passes stay unqualified. The compiler rejects a
`<script>` block in a page with `KW1309`, because a page has no owner to
receive it. Arbitrary inline JavaScript, script tags with attributes, and
executable state initializers fail with `KW1306`. The compiler never evaluates
them as authored source.

Nested loops use lexical scope. An inner loop can read every binding of its
parent loops. It can read them in its iterable, text, dynamic attributes,
conditions, component props, and event arguments. When a loop reuses a
binding name, the new binding hides the old one only in the nearest scope. A
following sibling sees the outer value again. Components receive evaluated
props and own those values. They do not inherit the caller's loop scope.

```html
<loop :for="account of accounts">
  <loop :for="role of rolesFor(account)">
    <account-role :label="format(account, role)" />
    <button on:click="select(account.id, role.id)">Select</button>
  </loop>
</loop>
```

### Text for readers without scripts

The build writes the fixed text of every page into the `noscript` part of its
HTML, in reading order. A search engine that runs no scripts, and a visitor
with scripts off, read the same words. A browser with scripts on does not show
this part.

| Written | Left out |
| --- | --- |
| Text of the page's components, of children in their slots, and of the layout component | A sentence with a value in braces: the whole heading, paragraph, link or text beside it |
| Headings, paragraphs, lists, tables, quotes and `pre` text, without attributes | Everything inside `<logic>`, `<loop>` and `<switch>`, and a sentence around such a part when the part can show text |
| Links with their fixed `href`, also a custom element with one, such as `<x-button href="/start">` | A bound `:href`: only the text of the link is written |
| The fixed `alt` text of a picture | A property that a component shows as `{title}`; pass the text as a child in a slot instead |
| The line "This page needs JavaScript." after the text | Elements with `hidden`, `<dialog>`, form values, `<svg>` and `<style>` |

A page without fixed text has only the last line. A page app with its own
`tac.mount` holds its own text, without the text of the site's layout. The
build evaluates no expression for this part, and there is no setting to turn
it off, because it holds only text that the page's files already hold
([ADR 0015](adr/0015-tac-is-exclusively-client-rendered.md)).

## Server REST endpoints

A `server/controllers/<Name>Controller.*` file defines REST endpoints.
`RequestRoute` gives the base path. Method annotations select HTTP verbs and
optional paths. The method returns either a value that can
be serialized to JSON, or an explicit response descriptor:

```javascript
@RequestRoute('/products')
@Public
class ProductsController {
  @GetRoute
  async getProducts() {
    return { products: await loadProducts() }
  }
}
```

The framework turns ordinary values into JSON responses. To return HTML, the handler
must provide the body and explicitly select `text/html`:

```javascript
@RequestRoute('/products')
@Public
class ProductsController {
  @GetRoute
  getProducts() {
    return {
      status: 200,
      headers: { 'content-type': 'text/html; charset=utf-8' },
      body: '<main><h1>Products</h1></main>',
    }
  }
}
```

The Server sends the HTML body unchanged. It performs no interpolation,
component expansion, control-tag evaluation, or server-side rendering. The framework
rejects `yon.html` with `YC1008`. This stops a project from gaining build-time handler
execution by accident.

A controller uses compile-time annotations, without a runtime annotation package:

- `GetRoute`, `PostRoute`, `PutRoute`, `PatchRoute` and `DeleteRoute`
  select the verb. Method names start with that verb, such as `getProducts`.
- `FromPath`, `FromQuery`, `FromBody`, `FromHeader` and `FromCookie`
  select argument values. Types validate arguments and model responses.
- Its providers are `@Service`, `@Store`, `@HTTPClient`, and `@Delegate`
  classes from the shared `server/<role>/` folders.
- `NeedsAll` infers the required dependencies. You write no
  constructor and no `Needs` list.

The framework checks role annotations before build or execution. A type and its file
must have the suffix that matches the role, and the file must be in the shared
role folder. Controllers live directly in `server/controllers/`. Old
`server/routes/`, `yon.*` entries and `OPTIONS.schema.json` are refused.
`OPTIONS` and `/api.json` publish schemas generated from the method types:
`OPTIONS` only to a caller that the route's access rule lets in, and
`/api.json` only for public routes. See
[Server annotations](YON_ANNOTATIONS.md) for the annotation names in each
language, scope semantics, and composition boundaries.

Every supported Client and Server source language also supports optional
[behavior annotations](BEHAVIOR_ANNOTATIONS.md): `Setup`,
`NeedsAll`, `CacheSettings`, `Cached`, `PageDefaults`, `Entity`, `Table`
and outbound `HTTPClient` with `GetRequest` and the other request annotations.

- Adapters that the application selects own storage and transport.
- The names are global in every language, so no source file imports them
  (ADR 0046).
- Other languages use markers that the compiler recognizes, plus native
  execution adapters.
- You install no package.
- The Client never runs on the server and never receives server credentials.
- Native page contexts have explicit cancellation and disposal. Synchronous
  runtimes check deadlines cooperatively.

The [annotation guide](BEHAVIOR_ANNOTATIONS.md) covers cache mutations,
explicit typed configuration, validation, and authorized Store queries
with derived method names.
[Project structure](BEHAVIOR_PROJECT_STRUCTURE.md) explains the shared role folders and the source-local annotation boundary.
The [Spring review](SPRING_ANNOTATION_REVIEW.md) separates the implemented
features from the deferred transaction and container capabilities.

`relay(command, request)` runs an explicit program without a shell. Its
stdout, stderr, and deadline are bounded, and the framework cleans up its process
tree. `.yckrrc.interpreters`, shebang handlers, and executable-handler
fallbacks are removed. `.yckrrc.workers` remains. Middleware and workers
can use any of the 15 Server languages.

A `StreamRoute` method is a stream: it answers GET with server-sent events,
and the Server sends each value it yields as one bounded event. Every Server
language streams, each with its own form of generator: an async generator in
JavaScript and TypeScript, a `Stream` or `Iterator` in Java and Groovy,
`iter.Seq` in Go, `impl Iterator` in Rust, `coroutine.yield` in Lua and
`yckr::Generator` with `co_yield` in C++
([Server annotations](YON_ANNOTATIONS.md) lists them all). When a
subscriber drops or a deadline passes, the framework ends the whole handler process
group.
The properties `runtimes.javascript`, `runtimes.python` and `runtimes.ruby`
in `server/application.json` choose the runtimes.

## Server runtime

`yckr --kw --k preview` and `yckr --kw --k serve` build the web output,
dispatch Server handlers, and watch project sources by default. If a rebuild
fails, the last good output stays available. `yckr --kw start` serves an
existing build and never rebuilds. It needs a running Server.

```sh
yckr --kw --k preview
yckr --kw --k serve --port 9000
yckr --kw --k serve --host 127.0.0.1 --no-watch
yckr --kw start --backend <url> --key-file <file> --port 8080
```

The default bind address is loopback. A non-loopback address requires the
explicit `--allow-non-loopback` flag.

`yckr --kw --k serve`, `yckr --kw --k preview` and
`yckr --k serve --production` first run bounded capability probes for every
runtime that the discovered Server entry points need. They run them before they
prepare output, bind a socket, report readiness, register routes or middleware,
or start workers. This also applies to `--no-bundle`. A static-only project needs no Server runtime.

- JavaScript and TypeScript share one JavaScript-runtime probe.
- Java and Kotlin share one Java-runtime probe.
- A missing executable is `KY2112`.
- A capability that is installed but unusable is still a bounded `KY2101`
  readiness failure.
- The C# probe resolves the installed SDK. It then builds a minimal project
  that the framework owns, with isolated temporary CLI and NuGet state. So an
  installation with only the runtime cannot report readiness.

`yckr --k doctor` uses the same set of probes. It reports configured overrides
by environment-variable name, never by executable path.

The runtime supports:

- exact and dynamic filesystem routes;
- standard HTTP methods, bodies, headers, and route parameters;
- before and after middleware, through the same supervised protocol;
- scheduled workers declared in `.yckrrc`;
- bounded, append-only topic logs, exposed as server-sent events;
- defensive response headers, and static serving that resists path traversal;
- hot updates of semantic CSS and services for development pages, with a safe
  reload fallback.

Topic subscriptions have these limits:

- at most 128 clients in total;
- at most 32 clients per topic;
- at most 32 active topics;
- 256 replay records kept for each active topic;
- at most 64 KiB per record;
- at most 16 MiB per log.

An `EventSource` without a cursor starts at the oldest kept record. When the
browser reconnects, it sends `Last-Event-ID` and resumes at the next record.
An explicitly stale cursor ends the stream with a named `topic-error` event.
Its JSON payload includes `code`, `message`, `category`, `guidance`, and
`terminal: true`. Clients should parse that event and call `close()`. For
`TY_TOPIC_CURSOR_STALE`, they should recreate the `EventSource` without
`?position=` to recover at the replay floor (the oldest kept record). When
capacity is full, the server returns HTTP 503. Close the attempted
subscription and retry with bounded backoff.

When a handler or middleware invocation fails, the response has a bounded
public message and an `x-yckr-request-id` header. The server writes a
redacted, structured failure event with the same request ID. The event also
names the `route` and the `handler` file. The ID sorts by time. Operators can use it to match a failure that the client sees, without
exposing child stderr or internal diagnostics over HTTP. A `KY2112` event adds
only the logical `runtime_family` and `failure_kind: "not_found"`. It does not
include the executable path, the operating-system error, environment values,
source, request body, or child output.

A handler that runs past its deadline (`KY2110`) answers
`504 Gateway Timeout`. A handler that is cancelled because the server is
stopping (`KY2111`) answers `503 Service Unavailable` with `Retry-After: 1`.
Other failures answer `500`.

A handler may write any amount of standard error. Past 64 KiB in one call,
the framework keeps the first 48 KiB and the last 16 KiB and drops the middle; the
call still succeeds. `TAC_HANDLER_STDERR=1` writes that output to `yckr`'s
standard error, and `"accessLog": true` in `client/manifest.json` writes one
line per request (see [Environment settings](#environment-settings)).

A handler writes operational logs on every answer with `YonLog`, in every Server
language: `YonLog.info("payment provider slow", {"upstream_ms": 2310})`, with
the levels `debug`, `info`, `warn` and `error`. `yckr` writes each one to its
standard error as `{"event":"handler.log","level","message","fields","truncated","request_id","route","handler"}`,
whether the call answers, fails or times out. A call keeps at most 100 log
lines; past that, one `handler.log_dropped` line counts what was left out.
Do not log secrets. See ADR 0127.

A socket closes with code 1013 when the browser does not read a message
within 10 seconds, or when the socket handler does not take one within 10
seconds.

OpenAPI generation and built-in telemetry from the legacy implementation are
deliberately out of scope.
[docs/PARITY_LEDGER.md](PARITY_LEDGER.md) gives the exact compatibility
decision and migration action for each public feature.

## Building targets

```sh
yckr --kw bundle --target web
yckr --kw bundle --target macos
yckr --kw bundle --target ios
yckr --kw bundle --target android
yckr --kw bundle --target linux
yckr --kw bundle --target windows
yckr --kw bundle --target all
```

Non-web targets host the same compiled Client HTML, CSS, and JavaScript in a
platform web view. There is no render-mode flag. There is no version of the
document built from native controls. Target-native services give operating
system (OS) access through a route-scoped `companion.invoke` bridge. Only the
packaged local application can use it.

| Target | Host | Output |
| --- | --- | --- |
| Web | bootstrap HTML, client render plans, CSS, modules, service worker | `dist/web/` |
| macOS | AppKit/WKWebView | `dist/macos/*.app` |
| iOS | UIKit/WKWebView | `dist/ios/*.app` |
| Android | Android WebView | `dist/android/*/*.apk` |
| Linux | GTK4/WebKitGTK | `dist/linux/` |
| Windows | Win32/WebView2 | `dist/windows/` |

Application authors still write semantic HTML and accessible custom elements:

```html
<design-button role="button" aria-label="Save">Save</design-button>
<design-app-bar role="banner" aria-label="Primary navigation">...</design-app-bar>
```

HTML and custom elements render through the platform's browser engine. Roles
are only accessibility semantics. They do not select adapters. The packaged
bundle owns navigation. Remote pages must never receive the application
bridge.

The native application identity lives in `client/manifest.json`
([ADR 0052](adr/0052-the-manifest-is-the-tac-configuration.md)). The
standard members name the app (`name`, or `short_name`), choose the entry
route (`start_url`) and give the icons (`icons`). The `tac.application` member
holds what the standard lacks: the bundle `id`, the `version` and the
`window`:

```json
{
  "name": "Catalog",
  "start_url": "/",
  "tac": {
    "application": {
      "id": "com.example.catalog",
      "version": "1.0.0",
      "window": { "width": 1024, "height": 768 }
    }
  }
}
```

The manifest is sent to every browser, so these values are public. Never put
a secret in it. A `tachyon.json` or `tac.config.js` file stops the build with
a message that says where each value moved; `yckr --kw migrate fix --write`
moves the plain values for you.

A platform output is only as supported as its published evidence. A
successful cross-build is `buildable`. It is not `native-tested` or
`supported`. See [docs/SUPPORT_TIERS.md](SUPPORT_TIERS.md).

## CLI reference

| Command | Purpose |
| --- | --- |
| `yckr --kw init [directory] --name <name>` | Create an app in a missing or empty directory. In a terminal it asks which parts, Client and Server languages, targets and examples you want; `--realm`, `--tac`, `--yon`, `--target` and `--features` give the same answers. It then checks the tools that the app needs and offers to install each one (`--yes`, `--skip-tools`) (ADR 0066) |
| `yckr --kw add language client\|server <language>`, `yckr --kw add target <target>`, `yckr --kw add feature <example>` | Add a language, a target or an example, with its tests and the same tool check |
| `yckr --kw --k preview [project]` | The development server: build, watch, run the Server, and hot-update. It refuses to start while a public method has no test, unless `--allow-untested`. With a native `--target`, it opens the native app against this server |
| `yckr --kw preview [project] --static` | Serve an existing bundle without the Server |
| `yckr --kw --k serve [project]` (alias `yckr --kw --k dev`) | The older development-server command: build, serve, run the Server, watch, and hot-update, on port 8080 by default |
| `yckr --k serve [project] --production --key-file <file>`, then `yckr --kw start [project] --backend <url> --key-file <file>` | Run the Server and serve an existing bundle, without building, watching or restarting; for a deployed server |
| `yckr --kw bundle [project] --target <target>` | Build web or native artifacts. `--native` stages the native host without packaging it |
| `yckr --kw native-bundle [project] --target <target>` | Build a selected native host |
| `yckr --kw --k test [project]` | Run the project's `Test` units. `--coverage` fails when a public method of an annotated class has no test case |
| `yckr --kw types [project]` | Write TypeScript globals for the composed JavaScript and TypeScript classes into `.tachyon/types/` (ADR 0053) |
| `yckr --kw api freeze [project]` | Save the API baseline that later builds compare against, in `server/api-baseline.json` |
| `yckr --kw cache [status\|clean]` | Report where the runtime and build caches live, or remove them |
| `yckr --kw doctor [project]`, `yckr --k doctor [project]` | Report the toolchains that the Client or the Server of the project needs; `yckr --kw doctor --install` offers to install each missing tool that the framework can install |
| `yckr --kw migrate check\|fix [project]` | Find what a project must change for this release; `fix` prints the automatic fixes and the manual steps, and `fix --write` applies the fixes (see [Migration](#migration-from-the-released-implementation)) |

`yckr --kw cache` manages the installation and runtime cache that `cache.dir` in
`~/.yckr/config.json` selects, including the shared copies of compiled Kotlin, Rust, Dart, Go and
Groovy handlers in `runtime/handlers-v1` (ADR 0037 amendment). It does
**not** inspect or clear a project's compiled handler cache at
`.tachyon/handlers`. For that cache, use the safe recovery procedure in
[the engineering standards](ENGINEERING_STANDARDS.md#handler-cache-operations).

Useful options:

```text
-v, --version
--diagnostic-format human|json
--target <target>[,<target>...]
--out-dir <project-relative-directory>
--no-incremental
--no-bundle
--no-watch
--no-self-restart
--watch
--static
--native
--arch x64|arm64|universal
--release
--host <address>
--port <0..65535>
--allow-non-loopback
--coverage
```

`--hostname` is another name for `--host`.

`--target` accepts one target, a comma-separated list, or `all`. Aliases such
as `browser`, `darwin`, and `win32` are still accepted. Multi-target output
always goes exactly to `dist/web`, `dist/macos`, `dist/ios`, `dist/android`,
`dist/linux`, and `dist/windows`. `--out-dir` selects another output root.
The target and the output root come only from these flags: the old
`TAC_BUNDLE_TARGET`, `TAC_PREVIEW_TARGET`, `TAC_TARGET` and `TAC_DIST_PATH`
variables have no effect. `YON_HOST`, `YON_HOSTNAME`, `YON_PORT` and
`YON_SKIP_BUNDLE` have no effect either. Set the address with `--host` and
`--port`, or with `server.host` and `server.port` in
`server/application.json`. To skip the bundle, use `--no-bundle`.
`--render-mode` is rejected. Native hosts run the
same Client document in their platform web view and do not select a rendering
mode.

The public command names from the latest standalone binary are still
accepted. `yckr --kw help` lists `doctor`, `migrate` and `api freeze` with the
other commands. The internal qualification command `handler invoke` is left
out of normal help.

### Long-running command readiness and shutdown

For `serve`, `start`, `preview`, and `bundle --watch`, standard error is a
stream of compact JSON lifecycle events. Parse it one line at a time. The
`runtime.signal_handlers_ready` event only proves which operating-system
signal handlers were installed. Despite its name, it does **not** prove that
the application is ready. Before you send traffic, wait for the command's
readiness line on standard output. For a deployed service, also wait for a
successful health probe.

The first supported signal emits `runtime.shutdown_requested` and requests a
graceful shutdown.

`serve`, `start` and the development server of `preview` drain:

- They stop accepting connections at once. They close hot-update, topic and
  handler streams and WebSockets (close code 1001).
- Requests that are already running get 10 seconds to finish
  (`TAC_SHUTDOWN_GRACE_SECONDS`, 0 to 300). A worker run or a topic delivery
  already in progress also gets that time; no new ones start.
- Requests still running after that are cancelled, and answer `503` with
  `Retry-After: 1`.
- Workers, the watcher and handler processes then get at most 3 more seconds.

Give the process at least the grace period plus 4 seconds before you force
it to stop, for example with Kubernetes' `terminationGracePeriodSeconds`.
`preview --static` may wait for connections to drain cooperatively, and
`bundle --watch` may finish its synchronous fingerprint pass or its current
bounded build. Supervisors should enforce their own grace period. A second
signal during graceful shutdown emits `runtime.shutdown_forced` and exits
immediately with one of these codes:

- `130` for Unix `SIGINT` or Windows CTRL-C;
- `143` for Unix `SIGTERM`;
- `131` for Windows CTRL-BREAK.

This interface cannot observe Unix `SIGKILL`, Windows `TerminateProcess`,
out-of-memory termination, or host shutdown.
[CLI Signal Lifecycle](SIGNAL_LIFECYCLE.md) describes the complete
structured event and privacy contract.

## Configuration and hooks

The optional root `client/manifest.json` is the web app manifest. A browser
installs the app from it. Its `tac` member is the Client's public configuration.
The build links it from every page and publishes it at `/manifest.webmanifest`.

The optional root `server/application.json` belongs only to the Server. The
whole file is the `yon` namespace, so it has no root key.

- `--profile <name>` adds the profile file `server/application.<name>.json`.
- CLI endpoint arguments take precedence over file values.
- A secret is a `${NAME}` placeholder in these files. Its value comes from the
  environment variable `NAME`, or from the ignored `.env` file at the project
  root.
- The private resolved Server snapshot never enters client bundles. Builds
  never open `.env`.
- Datasource and Redis settings configure adapters that the application owns.
  They do not open connections automatically.
- `yon.datasource.driver` is `postgresql`, `mysql`, `mariadb`, `sqlite`,
  `sqlserver` or `fylo`. The BYCKR driver takes `/absolute/root`. It
  serves repositories from a local document store instead of SQL
  ([ADR 0032](adr/0032-fylo-datasource.md)). The backend, KYCKR's
  `kyckr`, owns the drivers. Its release builds include every driver. A
  `kyckr` built from source has only `sqlite` and `fylo` unless it is built
  with `--features shipped` or `storage-all` (or one of `storage-postgres`,
  `storage-mysql`, `storage-sqlserver`; Redis is `storage-redis`).
- Restart the server to apply changes to private configuration.

See [Application configuration](APPLICATION_CONFIGURATION.md) for the
complete precedence rules, language examples, and deployment boundaries.

### Environment settings

These variables change how `yckr` builds and runs a project.

Three settings are not variables any more. `yckr --kw bundle --jobs <n>` (and
`yckr --kw build --jobs <n>`) sets how many WebAssembly toolchains run at once;
the default is a third of the CPU cores, from 1 to 4.
`yckr --kw --k preview --allow-untested` starts while a public method has no
test. `"accessLog": true` in `client/manifest.json` writes one
`{"event":"http.access","method","path","status","duration_ms","request_id"}`
JSON line to standard error per request; the path has no query string, and it
is off by default. The old `TAC_BUILD_JOBS`, `TAC_ALLOW_UNTESTED` and
`TAC_ACCESS_LOG` variables have no effect.

The old `YON_EGRESS_ENFORCEMENT` variable has no effect either. The setting is
now `egress.enforcement` in `server/application.json`. See
[Security boundary](#security-boundary).

The old `TAC_HANDLER_LOG_LEVEL` variable has no effect either. The setting is
now `handlers.loglevel` in `server/application.json`. It is the lowest `YonLog`
level that the server writes as a `handler.log` line: `debug`, `info` (the
default), `warn`, `error` or `off`. An unknown value means `info`.

| Variable | What it changes |
| --- | --- |
| `TAC_HANDLER_COMPILE_SECONDS` | How long one Server handler compile may run. Default 60, at most 900. `0` or a value that is not a whole number keeps the default. |
| `TAC_SHUTDOWN_GRACE_SECONDS` | How long `serve`, `start` and `preview` let running requests finish after a shutdown signal. Default 10, at most 300. `0` cancels them at once, and a value that is not a whole number keeps the default. |
| `TAC_HANDLER_STDERR` | `1` or `true` writes each handler call's standard error to `yckr`'s standard error as `{"event":"handler.stderr","request_id","route","handler","stderr","truncated"}`. It covers every kind of call, including streams, sockets and calls that fail, and leaves out `YonLog` lines, which are written as `handler.log`. The event holds the handler's own output, so turn it on only where that output may be logged. Off by default. |
| `TAC_CPP_TEST_COMPILER` | The compiler for C++ test units. Default `clang++`. |

`yckr --kw doctor` and `yckr --k doctor` name the tools that a project still
needs.

The paths of this machine's web-language toolchains are properties of the
`toolchains` object in `application.local.json`. The file is not checked in.
The tools read the nearest `application.local.json` in the current folder or a
parent folder, so one file in your home folder serves every project. A relative
path is read from the file's folder. Unknown keys are refused.

```json
{
  "toolchains": {
    "cppWasmCompiler": "/opt/emsdk/upstream/emscripten/em++",
    "swiftWasmSdk": "/opt/swift-wasm-sdk",
    "swiftWasmCompiler": "/opt/swift/usr/bin/swiftc",
    "kotlinWasmStdlib": "/opt/kotlin-wasm/kotlin-stdlib-wasm-js.klib",
    "teavmHome": "/opt/teavm",
    "javascriptRuntime": "/opt/node/bin/node"
  }
}
```

| Key | What it names |
| --- | --- |
| `cppWasmCompiler` | The `em++` that compiles C++ services to WebAssembly. Default `em++` on `PATH` (Emscripten 6.0.10 or newer). |
| `swiftWasmSdk` | The folder of the Swift SDK for WebAssembly, for Swift services on the web. |
| `swiftWasmCompiler` | The `swiftc` for Swift services on the web. Default `swiftc`. |
| `kotlinWasmStdlib` | The Kotlin/Wasm standard library (`kotlin-stdlib-wasm-js` `.klib`, the same version as `kotlinc`), for Kotlin services on the web. |
| `teavmHome` | The folder of the TeaVM 0.15.0 jars, for Java services. Without it, the tool can install TeaVM into its cache. |
| `javascriptRuntime` | The `node`, `bun` or `deno` program that runs JavaScript and TypeScript client test units. It is tried first. Without it, `node`, `bun` and `deno` on `PATH` are tried in this order. |

When the manifest sets `tac.origin`, the build writes `sitemap.xml` and
`robots.txt` itself. The sitemap lists every page route without a path
variable, except pages whose metadata sets `noindex`. A page route with a
path variable is listed once for each value that `tac.sitemap` names in a
data file under `client/shared/`:

```json
{
  "tac": {
    "origin": "https://example.com",
    "metadata": {
      "defaults": { "siteName": "Catalog", "image": "/shared/logo.png" },
      "routes": {
        "/": { "title": "Catalog", "canonical": "/" },
        "/products/_id": { "title": "Product {id}", "noindex": true }
      }
    },
    "sitemap": {
      "/products/_id": { "data": "/shared/data/products.json", "values": "/products", "field": "id" }
    }
  }
}
```

`values` is a JSON pointer to a list in the data file. `field` names the
member of each listed object that fills the path variable; leave it out when
the list holds strings. `{id}` in a title is the value of that path part; the
page fills it in from its address. A `canonical` or `image` that starts with `/` is
joined to `tac.origin`.

## Determinism and failure behavior

- Discovery and route ordering are canonical.
- Builds publish through a staging directory and an atomic swap.
- Incremental state is not trusted. The framework reuses it only after it verifies
  its digest.
- A failed build keeps the previous complete output.
- Repeated clean builds are byte-identical for identical inputs and
  toolchains.
- Artifact Manifest v1 records the target, inputs, outputs, toolchains,
  contracts, and digests.
- Diagnostics use stable `KW####`, `YC####` or `KY####` codes and can be emitted as JSON.
- During target builds, each real platform toolchain compiles the generated
  native source. Tests of the source shape do not replace that compilation.

## Security boundary

By default, the framework uses:

- loopback networking;
- escaped interpolation;
- no shell dispatch when the framework invokes its own tools;
- strict local asset schemes;
- bounded external input.

The native bridge is reserved for the packaged local document. Remote content
and subframes never get it. Native service code runs with the OS privileges of
the host process. It is not a sandbox, and it is not a fixed allowlist of
device APIs. [docs/THREAT_MODEL.md](THREAT_MODEL.md) documents the
threats and the remaining risks.

Handler child processes, warm or not, still have the developer
account's normal access to the file system. The process supervisor controls
the protocol and the lifecycle. It is not an operating-system sandbox for
hostile code. Deploy handlers inside the isolation boundary that your
environment requires.

The operating system confines the network access of handlers
([ADR 0113](adr/0113-the-operating-system-confines-handler-egress.md)). A handler, every process it starts and every
Gateway command can connect only to its server's outgoing request guard and
resource endpoint on loopback. The guard lets a request through only to a
host in `outgoing.hosts`. Raw sockets, UDP (DNS included), other loopback
ports and Unix sockets are refused. macOS uses Seatbelt (`sandbox-exec`), and
Linux uses Landlock (Linux 6.7 or newer) with a seccomp filter. Windows has
no layer that an unprivileged process can apply.

When the server cannot apply the layer:

- `yckr --k serve --production` does not start, and reports `KY2113` with the
  reason.
- `yckr --kw --k serve` and `yckr --kw --k preview` start, and log a
  `handler.egress_unenforced` warning.

Where the platform already limits egress, such as a serverless network
policy, a VPC egress rule or a container network policy, the server can run
with only the outgoing request guard. This needs two settings:

- The project sets `"egress": {"enforcement": "proxy"}` in
  `server/application.json` or in a profile. The default is `os`.
- The operator starts the server with
  `yckr --k serve --production --egress-floor proxy`.

The floor is the weakest enforcement that the operator allows. Its default is
`os`. A project that is weaker than the floor does not start, and `KY2113`
names both values. A development server has the floor `os` too, so put `proxy`
in a profile for production, such as `server/application.production.json`, and
add `--profile production`.

With both settings, `yckr --k serve --production` runs the guard without the
operating-system layer, and logs `handler.egress_unenforced` once. On Windows,
and on Linux kernels older than 6.7, `yckr --k serve --production` needs both.
A handler can no longer open a connection that is not HTTP, such as its own
database driver; managed storage goes through the resource endpoint and keeps
working.

### Server handler isolation

The server is serverless-first, so by default it keeps a handler's process
warm: the process that answers one request stays running and answers later
requests for the same handler, one at a time. An always-on server that wants a
clean process for every request can choose process mode in
`server/application.json`:

```json
{ "handlers": { "isolation": { "mode": "process" } } }
```

| `handlers.isolation.mode` | What runs a request |
| --- | --- |
| `warm` (default) | A warm handler process that serves many requests, one at a time |
| `process` | A new process for every request, stopped after the response |
| `firecracker` | The operator's Firecracker control program, described below |

In warm mode, `handlers.isolation.warm.maxrequests` (default 1000) sets how
many requests a process serves before the server replaces it, and
`handlers.isolation.warm.idleseconds` (default 60) sets how long an unused
process waits before the server stops it. The server also replaces a warm
process after a crash, a timeout, a cancellation or a protocol error.
Module-level state can survive between the requests one warm process serves;
a handler must not depend on it. Sockets always keep their own process. See
[ADR 0111](adr/0111-yon-keeps-handler-processes-warm-by-default.md).

Production operators can send JavaScript and Python handler execution through
a qualified Firecracker control program:

```json
{
  "handlers": {
    "isolation": {
      "mode": "firecracker",
      "firecracker": {
        "driver": "/usr/local/libexec/kyckr-firecracker",
        "pool": "production",
        "vcpus": 1,
        "memorymib": 256,
        "egress": "deny"
      }
    }
  }
}
```

The operator can set the weakest mode it allows with
`yckr --k serve --isolation-floor <warm|process|firecracker>` (default `warm`).
A project whose mode is weaker than the floor does not start (`KY2010`).
The server reads no environment variable for isolation: the old `YON_ISOLATION`,
`YON_WARM_*` and `YON_FIRECRACKER_*` variables have no effect. Warm values with
another mode, and Firecracker values outside Firecracker mode, are refused
with `KY2010`. Firecracker mode uses the same framed Handler Protocol,
deadlines, cancellation, bounded diagnostics, and response validation. It
currently rejects TypeScript with `KY2010` before it starts the driver. It
also rejects the prepared Java, PHP, Kotlin, C#, and Rust paths with
`KY2010`. The reason is that the driver contract has no boundary for
transferring their artifacts. On Windows, mode `firecracker` fails with
`KY2010` at startup, because Firecracker needs a Linux host with KVM and the
server cannot check the driver's file permissions there. The configured
control program and host must be qualified separately. Setting the property
alone does not prove hardware isolation. See
[ADR 0014](adr/0014-environment-selected-yon-isolation.md).

## Migration from the released implementation

Run the compatibility analyzer before you switch a project:

```sh
yckr --kw migrate check path/to/project
yckr --kw migrate check path/to/project --json
```

The report classifies each finding as `supported`, `changed`, or
`unsupported`. It names a required action for every result that is not
supported. The neutral compatibility corpus compares route graphs, HTTP
status, and semantic browser output against the latest standalone binary. It
does not compare generated artifacts, because their internal shape is
intentionally different.

The framework's own breaking changes have automatic fixes:

```sh
yckr --kw migrate fix path/to/project
yckr --kw migrate fix path/to/project --write
```

The first command prints every change and every manual step. `--write`
applies the changes. The command deletes imports from `tachyon:behaviors`,
and turns an old root middleware class `Handler` into class `Middleware` with
`before(request)` and `after(request)` when its HTTP method functions all hold
the same code. It lists the rest as manual steps: imports that rename the
names, other middleware, and files that break the one-class rule, with the
split to do.

It also moves old configuration into `client/manifest.json` (ADR 0052). From
`tachyon.json` it adds `name` and `start_url` when the manifest has none, and
`id` and `version` as `tac.application`; it deletes `tachyon.json` only when
every value moved and the file did not change after planning. From
`tac.config.js` it copies static fields that are plain data (`application`,
`scripts`, `styles`, `cache`, `metadata`, `origin`). It never runs the file
and never deletes it: computed values, `postBundle` and the file itself are
manual steps with the exact place each value goes. A value that differs from
one the manifest already has is a manual step, never an overwrite.

### Upgrading a 26.36.01 app

`yckr --kw migrate fix --write` upgrades the app that the `init` command of
26.36.01 made, with no manual edits:

- A route file whose one class is marked `@Controller`, with static `GET`,
  `POST`, `PUT`, `PATCH` or `DELETE` methods, becomes a controller in
  `server/controllers/`. For example, `server/routes/yon.js` becomes
  `HomeController.js` for `/`. The controller is marked `@RequestRoute` and
  `@Public`, and the verbs become `@GetRoute` and similar instance methods.
- Every page and component file with an old name gets its current name,
  `view.<ext>`: `view.html` for the markup and `view.css` for the styles. If a
  folder holds a file under both names, or another source file imports an old
  script by its name, the fix adds a manual step and leaves the file alone.
- Plain markup in a page moves to `client/components/page/<name>/view.html`,
  and the page places `<page-<name> />`. The root page uses `page/home`.
- A page's stylesheet is split. The rules that the global foundation
  stylesheet accepts, such as `body` colours, fonts and resets, go to
  `client/shared/styles/<name>-page.css`, which is listed in `tac.styles`. The
  other rules become the component's `view.css`.
- A page's script moves to `client/shared/scripts/<name>-page.js`, which is
  listed in `tac.scripts`. This happens only when the app has one page,
  because `tac.scripts` runs on every page.
- If `client/manifest.json` does not exist, the fix creates it. If it exists,
  the fix leaves it alone and adds a manual step that names the entries to
  add.
- In `.env.example`, a name that `.env` cannot set (`YON_PORT`, `YON_HOST`,
  `YON_HOSTNAME`, `YON_SKIP_BUNDLE` and others) is commented out, with a note
  that says where the setting goes now. Another refused name gets a `YON_`
  name, for example `database_url` becomes `YON_DATABASE_URL`. Values never
  change.
- `.env` is never written. `yckr --kw migrate check` lists each name in it that
  the Server refuses at startup (`environment.env_name`, `YC2010`), with its
  replacement. Rename those yourself and keep the values.

`yckr --kw migrate check` also reports page markup that `yckr --kw bundle`
refuses (`view.page_markup`, `KW1309`).

## Verification

The canonical local gate is:

```sh
cargo fmt --check
cargo check --workspace --all-targets --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --all-targets --locked --no-tests=fail
cargo nextest run --workspace --all-targets --all-features --locked --no-tests=fail
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
cargo deny check advisories bans licenses sources
```

The tests run with [cargo-nextest](https://nexte.st/). `.config/nextest.toml`
retries a failed test once by default, and a test that passes only on the retry is
reported as flaky.

The matching `docs/PHASE_*_EVIDENCE.md` files record the browser,
compatibility, native, recovery, soak, performance, and release lifecycle
commands, with their results. Some claims need hardware or credentials that
are not available. Those claims stay open. Nobody infers them from reading the
source.

## Rollback after a migration

A rollback across the mandatory-layer migration is one coordinated restore.
Restore the matching program, the project sources from before
`yckr --kw migrate fix --write`, and `.yckrrc` together. If you restore only one
of them, removed interpreter, shebang, or `Handler` fallback assumptions can
come back, or the older program can skip the new layout without an error. That
is not a supported rollback.
[Install a specific release, or roll back](#install-a-specific-release-or-roll-back)
gives the installer command.

The Rust implementation was written from scratch. Compatibility gates compare
it with the immutable v26.30.04 release binary, using neutral fixtures in
`corpus/`.
