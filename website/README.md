# KWYCKR website

This is KWYCKR's own website, and it is built with KWYCKR. Client views run in
the browser, and services give them their behavior (ADR 0030). The site is a
static bundle, so search also runs in the browser.

## Folders

```text
client/
  pages/        the routes: /, /docs, /docs/:topic, /docs/features/:id
  components/   the site shell, the home page sections and the docs parts (view.html, and view.css if needed)
  services/     one @Service class per file, in JavaScript, TypeScript, Dart, Rust, C#, F#, Go, Ruby, Kotlin or Swift
  utils/        utility classes with only static methods, such as NavigationUtils
  models/       TypeScript interfaces and Go structs the services share (ADR 0041, ADR 0045)
  tests/        a test unit for every service, plus separate test-only setups
  shared/       styles, the DuVay components, scripts, and the site data in data/
content/        every code example as a real file, with the docs text (see "Code examples")
runs/           one sample recorded run of a server example (see "Recorded runs")
server/         the server routes that run examples live: POST /api/snippets/{id}/runs (see "Live runs")
runner/         the snippet host and the runner image (Bun; not part of the site bundle)
client/manifest.json   the client configuration: page metadata, the shared script and stylesheet,
                       the sitemap settings and the native identity (ADR 0052)
```

A view reads a service by its instance name: `{search.results}` reads the
`results` field of `SearchService`.

Each annotated source file holds one class and its imports (ADR 0044). Rust
keeps the struct and that struct's `impl` blocks together, and Go keeps the
type and the methods on it together. Plain helper code becomes
a private method of its owner or a static method in `utils/`; pure data types belong in `models/`.
A `Test` class selects a sibling `<Name>TestSetup.<ext>` file by
its `configuration` name. The test setup never enters the site bundle.
Published examples follow the same rule in every supported language.
Behavior-only annotated helpers can also occupy separate files in existing
role folders without a stereotype; composition does not make them injectable.
Included role files retain their existing import restrictions: no relocatable
relative dependency imports. Empty controller-owned server markers contain no imports.

## Commands

| Command | What it does |
|---|---|
| `bun install` | Installs the Tailwind tools. |
| `bun run dev` | Writes the site data from `content/`, then starts the development server. |
| `bun run bundle` | Writes the site data from `content/`, then builds the site into `dist/web`. |
| `bun run content` | Writes `client/shared/data/docs.json`, `guides.json`, `features.json` and `languages.json` from `content/`. `content/generated-files.json` lists them. |
| `bun run content:check` | Fails when those files do not match `content/`. |
| `bun run test` | Runs the site tests. |
| `yckr --kw test .` | Runs the services' test units. |
| `bun run verify:snippets` | Builds and runs every code example on the site. |
| `bun run verify:snippets --suite=tsc` | Type-checks every JavaScript and TypeScript example project with `bun check`, using the `jsconfig.json` files that `yckr --kw init` writes. The suite keeps the name `tsc`; `bun check` reports the same diagnostics. |
| `bun run verify:snippets --suite=commands` | Runs every `yckr --kw` and `yckr --k` line of the `.sh` command blocks in `content/`, each in its own new project. A one-time command must exit 0. A `serve`, `dev`, `preview` or `start` line runs on port 0, must print `ready at`, answer `GET /` below 500 and stop when asked; a `start` line gets a `yckr --kw bundle` first. An `init` line runs in an empty folder with `--skip-tools`, so the check installs nothing. `yckr` lines use the launcher with the `kwyckr` and `kyckr` engines staged and pinned in a `yckr.lock`. Each run prints the paths and SHA-256 of the binaries from `KWYCKR_BIN`, `KYCKR_BIN` and `YCKR_BIN` (or the built defaults). Lines with a placeholder, a pipe, a native target, `cache clean`, `yckr --b` or another program are listed as not executed, with the reason. The run works in its own new folder under `commands/` in the scratch folder, removes only that folder, and ends with the counts by kind (`ty`, `yckr --kw`, `yckr --k`): passed, failed and not executed. |
| `bun run verify:snippets --feature=<id>` | Checks one feature, such as `--feature=iteration`. It runs only the features suite. |
| `bun run verify:snippets --section="<heading>"` | Checks one docs section, such as `--section="Security"`. It runs only the guides suite. Add `--suite=` to choose another suite, for example `--suite=tsc`. |
| `bun run verify:snippets --shard=<index>/<count>` | Runs one share of the steps, such as `--shard=2/3`, so several machines can split a run. Shard 1 also runs the checks that are not split. The shards of one count together run every step once. |
| `bun run verify:snippets --start-limit=<seconds>` | Sets how long an example's server may take to start or to answer one request, a language tool to answer or to check an example, and a browser to start or to load a page. A long build or test gets this time on top of its own limit. Use a higher value on a slow or busy machine, such as `--start-limit=300`. Without it the limit is 120 seconds. A server that stops before it is ready fails its example at once. |
| `bun run verify:snippets --no-cache` | Builds every example again, even one that passed before with the same inputs. Use it for a scheduled full run. |
| `bun run coverage:languages` | Lists, for each docs section and feature, which client and server languages have a tab and why each other language has none: a missing example, a build error that refuses it (with its error code), or not applicable. A section or feature marks a language as not applicable with `"notApplicable": ["js", "ts"]`, and it counts only when its text names the language and says why. Add `--json` for a report that tools read, or `--strict` to fail on a gap that has no example and no stated reason. |
| `bun run styles` | Refreshes each component's generated Tailwind region. Run it after you change a template. |
| `bun run styles:check` | Checks generated component regions and shared variable registrations without writing files. |
| `bun run check:responsive` | Checks the layout at many screen widths. Takes `--start-limit=<seconds>` too. |
| `node scripts/check-migration.mjs` | Runs an extra browser check on a website build you made before with `kwyckr bundle website --out-dir <dir>`. Set these environment variables first: `KWYCKR_BIN` (the `kwyckr` that made the build), `TAC_WEBSITE_OUTPUT` (the build folder), `TAC_WEBSITE_SOURCE_COMMIT` (the commit you built), `TAC_WEBSITE_ACCEPTANCE_RECEIPT` (where to write the JSON result) and `TAC_BROWSER_DEPENDENCIES` (a `node_modules` folder with Playwright). Takes `--start-limit=<seconds>` too. |

`verify:snippets` runs before the site is published. An example that does not
build is worse than no example.

`verify:snippets` remembers each build, test-unit and type-check step that
passed. The next run skips a step when all of its inputs are the same: the
example's files, the `kwyckr`, `kyckr` and `yckr` binaries, the lock files, the verifier scripts, the
`SNIPPETS_*` and `TAC_*` settings and the version of every toolchain (`rustc`, `dotnet`,
`swiftc`, `go`, `tinygo`, `emcc`, `dart`, `kotlinc`, TeaVM and the others).
A skipped step shows `(cached)`. HTTP and browser checks always run. A step that failed
is never remembered. The cache lives in `.step-cache` inside the staging
folder, never in the repository. Set `SNIPPETS_SCRATCH` to that folder,
on a build disk: without it `verify:snippets` stops at once with exit code 2,
and it never uses the system temporary folder.
When `verify:snippets` creates the folder itself, it writes a
`.snippets-scratch` marker there. Only a folder with that marker is cleaned:
at start the run removes its folders there that are older than 7 days and
cache entries older than 14 days. A folder without the marker is never
cleaned, so a folder that you name and that already exists keeps everything.
A full run adds gigabytes to it (about 5 GB with `--no-cache`).

`--suite=commands` does not run a line that builds or runs a native target.
It prints which release-extras step runs that line instead, from
`scripts/native-coverage.json`: `covered` (a step runs the line as written),
`close` (a step runs a close form, said in the note) or `none` (no step runs
it). A line that is not in the file counts as `none`. Signed builds count as
`none` until signing is set up. The run ends with three more counts: native
covered, native close form and native not covered. A `none` line is a skip,
not a failure. The file is a claim: the gate cannot prove it. Whoever changes
a release-extras step updates the file in the same change. When
`~/.local/share/tachyon-ci/release-extras.zsh` is readable, the run prints a
WARNING, never a failure, for each step that the file names and the script
does not contain.

The examples use the same cache as `kwyckr` itself: `cache.dir` in
`~/.yckr/config.json`, or the platform's default cache folder. A runtime that a
setup step installed there, such as Pyodide, is the one the examples use.

Client Rust, Swift, Kotlin and C# examples are compiled for the web, the way the
site ships them. When a language's web toolchain is missing, the verifier
stages native source instead and says so; with
`SNIPPETS_REQUIRE_TOOLCHAINS=1` the missing toolchain is a failure. Each
example keeps its `dist` folder between runs, so `yckr --kw bundle` reuses the
compressed files of a runtime that did not change.

## Code examples

Every example on the site is a real file under `content/`. Each page, topic,
section, feature and language entry has a small JSON file with its text. Its
`files` list gives the tabs in display order: `name` is the label the site
shows, and `code` names the file:
`{ "file": "server/controllers/ItemsController.py" }`.
`{ "include": "streaming/section.json" }` reads another JSON file. Paths are
relative to the JSON file and stay inside `content/`.

A docs section has a `heading` and may have a `summary` and a `body`. The site
shows the `summary` as a lede paragraph under the heading, then the `body`.
Search, the reading time and the language coverage audit read both.

A section folder is laid out like a small KWYCKR project: each example sits
at the path its tab shows. Three names differ so that git treats them as
examples: `example.env`, `example.gitignore` and `example.yckrrc` show as
`.env`, `.gitignore` and `.yckrrc`. A section with one example uses
`example.<ext>`. A `.txt` file is text that is not code: a tree, a table or
terminal output.

To change an example, edit its file, then run `bun run content`. To add one,
create the file in the section's folder at the path its tab shows, and add an
entry to `files`. Do not edit `client/shared/data/docs.json`, `features.json`
or `languages.json`: they are generated, and `bun run test` fails when they do
not match `content/` or when a file in `content/` is not used.
`bun run verify:snippets` builds and runs the examples. The "Edit this page"
link on a docs page opens the JSON file of that topic or feature.

`content/` is not part of the site: `yckr --kw bundle`, `yckr --kw preview` and `yckr --kw test`
read only `client/`, `server/` and the root configuration, and the root type
check skips it.

### Recorded runs

A server controller example with an HTTP route has a **Run** button. The button
shows the requests that `verify:snippets` sent to the controller and the
answers it gave: method, path, body, status, content type and response body.
The site does not run code: it shows what the example did when the release
was verified. A socket controller has no Run button.

Every controller tab in the generated data has `"run": "<id>"`, where `<id>`
is the first 16 hex digits of the SHA-256 hash of the controller's path under
`content/`. The id does not depend on any recording, so the generated data in
git stays the same. The browser loads `/shared/data/runs/<id>.json` when the
visitor presses Run; when that file is missing, the button says "No recorded
output in this build". The page loads it
from its own origin.

The recordings are refreshed and committed at each release. They live in
`runs/`, at each controller's path under `content/`:

1. `SNIPPETS_RECORD=1 bun run verify:snippets` records each controller
   that passes to `.runs/` in the staging folder (`SNIPPETS_SCRATCH`), at its path under
   `content/`. Each recording keeps a SHA-256 hash of every example file the
   run used, and the version of the server engine that gave the answers. The release gates run this on the release commit, with every
   server toolchain, Redis and a `kwyckr` built with all storage features.
2. Before the release branch is cut, the recordings replace the contents of
   `runs/` in a commit to `develop`
   (`rsync -a --delete <staging folder>/.runs/ runs/`).
3. `bun run content` publishes each recording in `runs/` whose files still
   match their hashes to `client/shared/data/runs/<id>.json`, and lists the
   recordings it left out. An example that changed after it was recorded
   shows "No recorded output" until the next release records it again.
   A recording made with another server engine than the pinned one counts as
   stale too. It stays published, and the command prints how many there are.
4. `bun run bundle`, which the release workflow runs, runs step 3 and then
   `yckr --kw bundle`, which copies them into the site.

`client/shared/data/runs/` is not in git. `bun run content --runs <folder>`
publishes the recordings in another folder instead of `runs/`, for example
fresh ones from a local `verify:snippets`.

### Live runs

Under the recorded output, the Run panel has a form, filled in from the
recording, where a visitor can change the path (with a query after `?`) and
the body, then press **Run live**. The page sends the run to
`POST /api/snippets/{id}/runs` on the page's own origin.
The manifest declares no `tac.yon.origin`, so the build writes no API origin
and the client sends every HTTP client call to the origin of the page. On
`kw.yckr.dev` and on the private staging name the front
door sends the path `/api/snippets/*` to the runner and every other path to
the site. The page and the API share one origin, so no CORS is needed
and `server.origins` stays empty. When nothing answers, as on a static preview, the page says so and keeps the
recorded output.

A live run goes through three parts, all in one container. Each server in
it, the website and every example, is a production pair started through
`yckr`: the runner writes an owner-only (0600) key file with one random
secret, starts `yckr --k serve <project> --production --key-file <file>
--port 0`, reads the backend address from the `kyckr ... ready at` line,
then starts `yckr --kw start <project> --backend http://<address>
--key-file <file> --host 127.0.0.1 --port <port>` and reads the frontend
port from the `kwyckr ... ready at http://...` line (on standard output or
standard error). Stopping a server stops both processes.

1. The website pair serves `server/`. `SnippetRunController` is `@Public`.
   It passes the run, and the client address that `kwyckr` puts in `X-Real-IP`
   (`server.proxies` trusts only loopback), to the snippet host. The address
   reaches the host as `X-Snippet-Client`. `server/application.json` lists
   the host as `snippets.localhost` in `outgoing.hosts`; that is the only
   loopback name a confined handler may reach. `server.hosts` lists
   `api.kwyckr.internal` and `api.tachyon.develop.localhost`, the Host names
   that the edge proxy in front of the runner sends. The page has no API
   origin: it calls `/api/snippets` on its own origin (`kw.yckr.dev`, or
   the private staging name), where the front door sends
   that path to the runner.
2. The snippet host (`runner/`, run with `bun runner/main.ts`) listens on
   `127.0.0.1:8100` and refuses other peers. It refuses an example that was
   not staged for this build, a path that is not one of the example's routes,
   a body over 16 KiB or more than 16 query values. It allows 10 runs a
   minute and 200 a day for each client address (429 with `Retry-After`),
   runs at most 4 at once with 16 waiting (503 beyond that), and stops an
   answer at 64 KiB and a run at 10 seconds (`outcome: "timeout"`). The
   first run on a newly started example server may take 20 seconds, because
   on a fresh machine, such as a new AWS Lambda environment, the language's
   files may still be loading.
3. For each example, the host starts the example's own pair on first use, from a copy in a temporary folder, with a cleared environment and
   the profile file `server/application.runner.json`, which sets
   `handlers.isolation.mode` to `process`, so every request gets a fresh
   process under the operating system's egress confinement. The backend also
   starts with `--isolation-floor process`, so an example that asks for a
   weaker mode does not start. From its own environment the host
   passes on only `PATH`, the toolchain folders (`DOTNET_ROOT`, `JAVA_HOME`,
   `RUSTUP_HOME`, `CARGO_HOME`, `GOROOT`) and
   `YON_EGRESS_ENFORCEMENT`. The example's key file is in its temporary
   folder and is deleted with it. The host also writes `.yckr/config.json`
   there, with the shared cache folder from `SNIPPET_HOST_CACHE` and the
   folder of the staged engines from `SNIPPET_HOST_ENGINES`. Set
   `YON_EGRESS_ENFORCEMENT=proxy` only where the platform already blocks
   outgoing traffic, such as a Lambda function with no network rules
   (ADR 0113). An example server that has been
   idle for 60 seconds stops and its folder is deleted; at most 4 run at once.

`SNIPPETS_STAGE_RUNNABLE=<folder> bun run verify:snippets` writes each
controller that passes to `<folder>/<id>/project`, with `runnable.json`
(its source, language and route templates). Examples that need the document store are
left out. `node scripts/stage-runner-image.mjs --out <context> --yckr <Linux yckr>
--kwyckr <Linux kwyckr> --kyckr <Linux kyckr> --runnable <folder>
--website-dist <dist/web>` gathers the image context, and
`docker buildx build --build-arg TOOLCHAIN_IMAGE=<Linux toolchain image>
<context>` builds `runner/Dockerfile`. The image keeps only what the server
handler languages need at run time, on a plain Ubuntu base of the same
release as the toolchain image:

- From the toolchain image it copies `/opt/tachyon` without Swift (the server has no
  Swift handlers), .NET's WebAssembly workloads and older runtimes, Rust's
  clippy, rustfmt and WebAssembly target, nextest and sccache. Every
  compiler stays: `kyckr` checks each one and puts its version in the
  handler cache key, so a bundled handler still needs the compiler that
  built it.
- From Ubuntu it installs the JDK, `php-cgi` and Lua packages that the
  toolchain image has, so their versions stay in step with
  `vm-setup-linux.sh`, plus clang, g++, `perl` (the relay examples) and the
  libraries Ruby and .NET load.
- It adds the AWS Lambda Web Adapter, the `yckr` launcher, the website and
  the staged examples. `kwyckr` and `kyckr` are staged in
  `/opt/snippet-host/yckr-engines/<kw|k>/<version>/linux-<arch>/` with their
  SHA-256 files, at the version in `ENGINE_VERSION` (`0.0.0-local` by
  default, the version `scripts/product-binaries.mjs` stages local builds
  at). The container links them into `SNIPPET_HOST_ENGINES`
  (`/tmp/yckr-engines`, which stays writable on Lambda, because `yckr` locks
  an engine's folder) before it starts, so `yckr` never downloads an engine. The build bundles every example with `kwyckr bundle .`
  and then deletes the shared copy of each compiled handler, since
  each example keeps its own.

The container starts `bun runner/main.ts`, which starts the snippet host and
the website pair, with the frontend on port 8000.

`bun scripts/check-runner-image.mjs --example <runnable.json> --host-url
http://127.0.0.1:8100 --website-url http://127.0.0.1:8000` checks a running
image: it copies into the container and runs there, after
`source /opt/tachyon/runner-env.sh`. It passes only when the snippet host
answers its health check, the example runs through the host, the website
page loads, the example runs through the website with the Host name
`api.tachyon.develop.localhost`, and the website refuses the Host name
`stranger.example` with 403. A `*.localhost` name is always allowed, so the
refusal check needs a name that is not local.

To try it on this machine, stage some examples, run `kwyckr bundle .` in
each `project` folder, build the site, and run
`SNIPPET_HOST_PROJECTS=<folder> SNIPPET_HOST_YCKR=<yckr>
SNIPPET_HOST_ENGINES=<engine folder> SNIPPET_HOST_WEBSITE=$PWD WEBSITE_PORT=8040
bun runner/main.ts`; the site and its API are then at
`http://localhost:8040`. `SNIPPET_HOST_ENGINE_VERSION` picks the engine
version (default `0.0.0-local`). The old name `SNIPPET_HOST_TY` still
names the launcher when `SNIPPET_HOST_YCKR` is not set.

## Styles

DuVay gives the fixed structure, and Tailwind gives the small details. Both use
the same class specificity, so the stylesheet orders them with layers:

```css
@layer duvay, theme, base, components, brand, utilities;
```

`tailwind.src.css` turns DuVay's design tokens into Tailwind utilities. So a
template writes `text-sm` or `border-line` instead of an inline style, and both
follow the light and dark themes. Tailwind is generated without Preflight, its
base reset, because DuVay owns the base layer.

`client/shared/styles/site.css` holds only the theme variables, the default
font and color of the body, and the contrast and reduced-motion resets. It
imports the DuVay stylesheet, and the manifest's `styleSources` entry pins that
file. The two DuVay scripts are listed in `tac.scripts` like any other script,
and `scriptSources` gives the hash of each one. The vendor folder records the
DuVay version, its MIT license and where each file came from.

`duvay-wc-site.min.js` holds only the DuVay components that the views use
(`w-app-bar`, `w-btn`, `w-container`, `w-divider`, `w-expansion-panel` and
`w-expansion-panels`). The full component bundle is about 134 KiB as sent and
put every route over the script budget. `PROVENANCE.json` names the DuVay
commit, the source files and their hashes, and the bundler. When a view starts
to use another DuVay component, add its module to `build.modules` and
`build.inputs`, then run `DUVAY_SOURCE=<DuVay checkout> bun run duvay`. It checks the source
hashes, rebuilds the file and stops with the new hash when the output changed;
put that hash in `PROVENANCE.json` and `tac.scriptSources`.

Each component keeps its layout and text styles in `view.css`, next to its HTML.
`bun run styles` reads each template on its own with the pinned Tailwind
scanner and compiler. In that component's `view.css` it replaces only the
generated region, and it keeps the rules you wrote outside that region.
Tailwind's CSS `@property` registrations are global, so they live in
`tailwind-properties.css`; KWYCKR still scopes the generated selectors to
their component. The site loads no shared utility stylesheet and no script that
makes styles.

If this machine keeps dependencies outside the source folder, set
`TAC_WEBSITE_DEPENDENCIES` to the website's `node_modules` folder when you
run the generator. You do not need a dependency link inside the synced source.

The theme is dark until the visitor picks another one. `site.css` gives the
page a dark background while the root has no `w-theme` attribute, so the first
paint is dark. `shared/scripts/ThemeDefault.js` is listed in
`tac.blockingScripts`, so the build links it as a classic script before the client
runtime and it runs before the first paint. It saves `dark` when nothing is
saved, because DuVay's behaviour script falls back to `light`, and it sets the
saved theme on the root `w-theme` attribute, so a saved light theme is light
from the first paint. DuVay's script then keeps that theme, and its
`w-theme-toggle` button changes and saves it.
Preference access stays in services. `DocumentationUtils` and `PlatformUtils`
contain only stateless static methods at the canonical shared utility root.

## Sitemap and robots

The build writes `sitemap.xml` and `robots.txt` itself, because
`client/manifest.json` sets `tac.origin`. The sitemap lists the static pages
and, through `tac.sitemap`, one address for each guide in `docs.json` (`order`)
and each feature in `features.json` (`features[].id`), so it matches the site
that was built. Every page has a canonical URL and Open Graph and Twitter
metadata from `tac.metadata`.
