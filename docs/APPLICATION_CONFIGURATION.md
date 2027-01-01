# Application configuration

YCKR splits configuration in two ways: by realm (Client or Server) and by
secrecy (public or private).

| File | Owner | Secrecy | What it holds |
| --- | --- | --- | --- |
| `client/manifest.json` | Client | Public | The web app manifest. Its `tac` member is the Client's public configuration. The whole file goes to every visitor ([ADR 0034](adr/0034-tac-configuration-is-the-web-app-manifest.md)). |
| `server/application.json` | Server only | Not secret | Application Configuration v3. The file is the `yon` namespace itself. KYCKR reads its members as `yon.*` paths. The file has no root key. |
| `.env` in the project root | Server only | Private | Server secrets. |

ADR means Architecture Decision Record.

Both kinds of files (JSON and `.env`) use bounded parsers. They add no new
dependency. The configuration parser itself adds no dependency for a file
format.

At startup, the Server also initializes the datasource and Redis resources
that you configure. For connection settings and repository injection, see
[Managed storage](MANAGED_STORAGE.md).

`yon.datasource.driver` accepts:

| Driver | `yon.datasource.url` | Credentials |
| --- | --- | --- |
| `postgresql` | `postgresql://host:5432/catalog` | `.env` username/password |
| `mysql`, `mariadb` | `mysql://host:3306/catalog` | `.env` username/password |
| `sqlite` | `sqlite::memory:` or `sqlite:///absolute/existing.db` | None |
| `sqlserver` | `sqlserver://host:1433/catalog` | `.env` username/password |
| `fylo` | `/absolute/root` | None; no TLS keys either |

The `fylo` driver ([ADR 0032](adr/0032-fylo-datasource.md)) has special rules:

- It takes only `driver`, `url`, `timeout` (the deadline of each store call
  in milliseconds, 1000 to 60000, default 5000), `startup` (extra time for
  start-up requests per handler answer, 1000 to 120000, default 20000) and
  the store-call log settings `slowcall` and `logcalls`, which every driver
  takes.
- Its root directory must already exist, and the path must be written in
  canonical form.
- It runs a local `fylo` subprocess. It does not connect to a database server.
- So it takes no `username` and no `password`.
- Its collections are created by the application with
  `dataSource.createCollection(name)`, not by this file. See
  [MANAGED_STORAGE](MANAGED_STORAGE.md#byckr) for names, documents, scroll and
  the queue.

## Files and paths

`client/manifest.json` is the web app manifest. A browser installs the app from
this file:

```json
{
  "name": "Catalog",
  "short_name": "Catalog",
  "start_url": "/",
  "display": "standalone",
  "tac": { "api": { "url": "/api" } }
}
```

`server/application.json` is the Server configuration. It holds no secret
values. Where a property needs a secret, its value is a placeholder, `${NAME}`:

```json
{
  "server": { "host": "127.0.0.1", "port": 8080 },
  "datasource": {
    "driver": "postgresql",
    "url": "postgresql://localhost:5432/catalog",
    "username": "${DATABASE_USER}",
    "password": "${DATABASE_PASSWORD}"
  },
  "auth": { "signing": { "key": "${AUTH_SIGNING_KEY}" } },
  "catalog": { "page": { "size": 20 } }
}
```

`.env` holds the secret values. The values below are examples. They are never
real credentials:

```dotenv
DATABASE_USER=replace-me
DATABASE_PASSWORD=replace-me
AUTH_SIGNING_KEY=replace-me
```

Rules for `.env`:

- Do not commit `.env`.
- When it helps, commit a `.env.example` file without secrets.
- KYCKR loads only the exact `.env` file in the project root.
- A production secret manager may create that file. The file must pass the
  same checks as other private configuration inputs: it must be a regular file,
  and KYCKR does not follow links to it.

Path rules:

- A JSON path segment starts with a lowercase ASCII letter. The rest is
  lowercase letters or digits.
- Underscores, dots and empty segments are never literal JSON keys.
- Arrays are values. A path cannot index into an array.
- Numbers and booleans stay typed JSON values.

An annotation may write a path as one name in capitals. Each underscore then
starts another nested key:

| Name in an annotation | Canonical path |
| --- | --- |
| TAC_API_URL | tac.api.url |
| YON_SERVER_PORT | yon.server.port |
| YON_CATALOG_PAGE_SIZE | yon.catalog.page.size |

These names are only another way to write a path. They are not environment
variables: a line such as `YON_CATALOG_PAGE_SIZE=40` in `.env` changes no
property.

### Secret placeholders

A `${NAME}` placeholder in `server/application.json` or in a profile takes its
value from a secret:

- KYCKR looks for `NAME` in the environment of `yckr` first, then in `.env`.
- When neither has it, the Server stops with `YC2010`. The message names the
  secret and the property. It never shows a value.
- The placeholder is the whole value. Text around it, such as
  `"prefix-${TOKEN}"`, is refused with `YC2010`.
- The value is always text. For a number or a boolean, write the value itself
  in the JSON file or in a profile.
- The name starts with an uppercase letter and holds only uppercase letters,
  digits and underscores, at most 128 bytes.
- `client/manifest.json` is public, so it cannot hold a placeholder.

`.env` never replaces a property by itself. To give one environment another
value, use a [profile](#profiles-and-precedence).

## Field reference

### `client/manifest.json`

This file is a standard web app manifest:

- A browser reads its standard members to install the application.
- KWYCKR reads a few of them for native builds.
- The `tac` member is the whole Client configuration (ADR 0052). There is no
  `tac.config.js` and no `tachyon.json`; a build refuses both and says where
  each value moved.

Treat the whole file as public. KWYCKR publishes it at
`/manifest.webmanifest`, without the build settings of `tac`. Never put a
secret in it, including in `tac.application`.

| Member | Meaning | Read by |
| --- | --- | --- |
| `name` | The application's name. A native build uses it to name the app and the executable (it uses `short_name` when `name` is absent). 1 to 64 printable characters. | browser, native |
| `short_name` | The label that a launcher shows. | browser, native |
| `start_url` | The route where the application opens, and the entry route of a native build. It must be a canonical local route. | browser, native |
| `icons` | `[{ "src", "sizes" }]`, with local bundle paths. A native build uses the largest raster icon. A manifest with only SVG icons gets no native icon. | browser, native |
| `theme_color` | The color of the browser's interface around the page. KWYCKR publishes it as written. When it is a text value that is not blank, every page head also gets `<meta name="theme-color" content="…">` with that value, HTML-escaped, so the color applies before installation. A native build writes the same tag into its pages. On Windows 11 the app also colors its title bar with it when it is written as `#rgb` or `#rrggbb`, and picks black or white title text by contrast. A Linux app does the same with a GTK header bar, which then replaces the window manager's title bar. An iOS app fills the area behind the status bar with it, and an Android app its status and navigation bars, each with dark or light bar text by contrast. A macOS app with a standard title bar colors its title bar with it and picks the dark or light window appearance by contrast; the page keeps following the system appearance. Other forms and Windows 10 do not use it, and the build prints a note. A number or another JSON value writes no tag. The manifest has one theme color: there is no light and dark pair (ADR 0052 amendment). | browser, build, native |
| `display` | How the installed application shows: `fullscreen`, `standalone`, `minimal-ui` or `browser`. KWYCKR publishes it as written; any other value stops the build (`YC1601`). A Windows app with `fullscreen` opens borderless and covers the monitor; the page can leave full screen only with the `fullscreen` window control. A Linux app with `fullscreen` starts full screen, and a macOS app starts full screen in its own space. An iOS app with `fullscreen` hides the status bar, and an Android app hides the status and navigation bars until a swipe from the edge shows them. The other values open a standard window and keep the bars. | browser, native |
| `background_color` | The color behind the page while it loads. KWYCKR publishes it as written. When it is written as `#rgb` or `#rrggbb`, an iOS app also colors its launch screen and the web view behind the page with it, and an Android app its window, its splash screen (Android 12 and later) and the web view. The macOS, Windows and Linux apps color the window and the web view behind the page with it, so the page area shows it before the first paint (on Windows, with an integrated title bar, only the web view). Other forms do not apply natively, and the build prints a note. | browser, native |
| `orientation` | The orientations the installed application may show: `any`, `natural`, `landscape`, `landscape-primary`, `landscape-secondary`, `portrait`, `portrait-primary` or `portrait-secondary`. KWYCKR publishes it as written; any other value stops the build (`YC1601`). An iOS app lists the matching interface orientations in `Info.plist` (`natural` means portrait, and a locked orientation also asks iPadOS for full screen), and an Android app sets the activity's `screenOrientation`. Without it, both turn with the device. Desktop windows have no orientation. | browser, native |
| … | Other standard members for browser install. KWYCKR publishes them as written. | browser |
| `tac` | Client's public configuration (ADR 0034). It binds with `TAC_` names and `tac.` paths. Keys are lowercase. Names that look like secrets are not allowed. The KWYCKR members below are read by the build and are not service configuration. | Client services |
| `native` | The public IDs of the signed native apps: `apple.teamId`, `android.certificateSha256`, `windows.publisher` and `linux.maintainer`, all text. A release build and the `.well-known` files of the web build read them (see "Signing a release package" and "Links to the app" below). The web app manifest publishes them as written. | build, native |
| `tac.application.id` | Bundle identifier in reverse-DNS form, such as `com.example.catalog`. Without it, the id is derived from the project folder. | native |
| `tac.application.version` | The version people see, such as `1.4.0` (1.0.0 unless set): up to 64 letters, digits, `.`, `-` or `+`. It is `CFBundleShortVersionString` on macOS and iOS, `versionName` on Android, the file and product version of the Windows executable and its manifest, and `X-Tachyon-Version` in the Linux desktop entry (the desktop entry format has no version key) and the AppStream release and `.deb` version of a Linux release, which needs a version that starts with a digit. macOS, iOS and Windows need one to three numbers separated by dots, such as `1.4.0`, and Windows needs each number to be at most 65535; another version stops a build for those targets (`YC1601`). | native |
| `tac.application.build` | The build number, a whole number from 1 (1 unless set). Raise it for every build you hand out. It is `CFBundleVersion` on macOS and iOS, `versionCode` on Android (at most 2100000000), the fourth number of the Windows file version (at most 65535, so `1.4.0` with build 12 is `1.4.0.12`), and `X-Tachyon-Build` on Linux, where a release also uses it as the `.deb` revision (`1.4.0-12`). | native |
| `tac.application.window` | `width`/`height`: 1024 by 768 unless set, each from 64 to 16384. macOS, Windows and Linux open the window's content (the page, without the title bar or header bar) at this size; Windows counts device-independent pixels, so the window keeps its size on a high-DPI screen. `minWidth`/`minHeight`: the smallest content size the user can drag the window to on macOS, Windows and Linux. `controls`: the window controls that a page may use (`close`, `fullscreen`, `maximize`, `minimize`, `resize`, `title`). A page may use none unless they are listed. On iOS only `title` applies (the scene title), for pages and linked Swift and Rust services; the other controls answer `granted` false there and the build prints a note. `titleBar`: `standard` (default) or `integrated`; on macOS an integrated title bar lets the page reach the top edge under the real window buttons, sets `--tac-titlebar-height`, `--tac-titlebar-leading-inset` and `--tac-titlebar-trailing-inset`, and moves the window from elements marked `data-tac-drag-region` (ADR 0098). On Linux the page also reaches the top edge, under GTK's own window buttons, with the same three properties and drag regions; the menu bar moves into a main menu button beside the window buttons, and `theme_color` colors no header bar. On Windows the page reaches the top edge under the system caption buttons, with the same three properties; WebView2 moves the window from drag regions, the menu bar moves into the window menu (Alt+Space), and the window resizes from its sides and bottom. On iOS and Android the page draws edge to edge, under the status bar: `--tac-titlebar-height` is the status bar's height (the top safe-area inset on iOS), and the leading and trailing properties are the side insets, such as a camera cutout in landscape. Mobile apps have no window buttons or drag regions, and the Android navigation bar still pads the page. `titleBarButtonInset`: `{ "leading", "top" }` in points (0 to 200), only with `integrated`; on Linux `leading` is measured from the window edge where each group of buttons sits; Windows ignores it and prints a note, because it cannot move the caption buttons. | native |
| `tac.application.permissions` | The reason the app gives when it asks the user for a browser API, such as `{"geolocation": "Shows stores near you", "notifications": "Order updates", "camera": "Scans the code on your other device"}`. Only `camera`, `geolocation`, `microphone`, `notifications`, `peers` and `screen` take a reason, each must also be in `tac.browserApis`, and each reason is 1 to 200 characters of plain text. A native build for iOS, macOS or Android that grants `camera`, `geolocation` or `microphone` without a reason, an Android build that grants `notifications` without one, or an iOS build that grants `peers` without one, stops with `YC1601`. iOS and macOS show it from `Info.plist`; Android uses it for its permission rationale; the code scanner's camera view shows the `camera` reason on every target; the `peers` reason is the iOS local network prompt (`NSLocalNetworkUsageDescription`); the `screen` reason is optional and no system shows it yet (ADR 0065 amendment, ADR 0129, ADR 0130, ADR 0140). | build, native |
| `tac.application.minimumSystem` | The oldest system each native app runs on: `ios` and `macos` as versions such as `"18.2"`, `android` as an API level such as `28`, `windows` as the WebView2 Runtime version such as `"119.0"`, and `linux` as the WebKitGTK version such as `"2.46"`. Without it, each app uses the host's own floor (iOS 17.4, macOS 13.0, API level 26, WebView2 118.0, WebKitGTK 2.40), raised to what the bundled services need: Kotlin services that run as WebAssembly with garbage collection need iOS 18.2, macOS 15.2, WebView2 119.0 or WebKitGTK 2.46; Dart services also import the JavaScript exception tag (`WebAssembly.JSTag`), so they need iOS 18.4, macOS 15.4, WebView2 119.0 or WebKitGTK 2.48 (ADR 0033 amendment of 2026-10-25); Java services also need WebAssembly exception references, so they need iOS 18.4, macOS 15.4, WebView2 137.0 or WebKitGTK 2.48 (ADR 0083 amendment); the build prints one note. A value below either floor stops the build (`YC1601`) and names the languages. Android keeps its API level, because Google Play updates the web view apart from Android, and the note names Android System WebView 119, or 137 with a Java service. The Windows and Linux apps check the installed web view at startup and show a readable message instead of a blank window (ADR 0033 amendment). Component styles compile to CSS `@scope`, so the iOS and WebView2 floors are the first versions that run it; the macOS, Android and Linux builds of an app with component styles print a note that they need Safari 17.4, Android System WebView 118 or WebKitGTK 2.44 (ADR 0108). | native |
| `tac.application.links` | The links that open the app: `{"schemes": ["myapp"], "hosts": ["example.com"]}`. `schemes` lists up to 16 lowercase URL schemes (a letter, then letters, digits, `+`, `-` or `.`; not `http`, `https`, `mailto`, `file` or a scheme KWYCKR uses). `hosts` lists up to 16 lowercase host names for verified web links. Anything else stops the build (`YC1601`). A link with a listed scheme, or an `https` link to a listed host, opens the app at the route of its path with its query; an unknown route opens `start_url`. macOS and iOS claim the schemes in `Info.plist`, Android in intent filters (the hosts with `autoVerify`), Linux in the `.desktop` file, and Windows under `HKCU\Software\Classes` when the app starts (a `--release` MSIX package declares them instead). A link that arrives while the app runs goes to the open window. With `hosts`, the web build writes `/.well-known/apple-app-site-association`, `/.well-known/assetlinks.json` and `/.well-known/windows-app-web-link` from the settings in "Links to the app" below; a signed macOS release with `signing.macos.provisioningProfile` claims them as associated domains, and a Windows `--release` package as app URI handlers. Each native build prints a note for what its target does not do yet (ADR 0106). | build, native |
| `tac.nativeCapabilities` | The operating system features that native services may use, such as `["filePicker", "loginItem"]`. Each name may appear once. `filePicker` opens the file dialog. `loginItem` lets a macOS app start at login (ADR 0154). Without the grant, every call answers `denied` before a dialog opens or a setting changes. The grant does not replace the user's consent or the platform's signing entitlements (ADR 0089). | build, native |
| `tac.origin` | The site's public address, such as `https://example.com`, without a path. It turns on the built-in `sitemap.xml` and `robots.txt`, and a `canonical` or `image` that starts with `/` is joined to it. | build |
| `tac.scripts`, `tac.styles` | Up to 8 local paths each, such as `/shared/app.js`, linked into every page. Each script is a deferred `type="module"` script after the Client runtime, and usually runs before Client's first render: wait for the `tachyon:rendered` event on `document` (`detail.first` is `true` for the first render), or check `document.documentElement.dataset.tachyonRendered === 'client'` first. Client keeps the nodes and attributes such a script adds to elements Client rendered (ADR 0137). | build |
| `tac.blockingScripts` | Up to 8 local paths, such as `/shared/scripts/ThemeDefault.js`, linked into every page as classic `<script src>` tags before the Client runtime (`/.tachyon/tac-client.js`). Each one runs before the first paint, for example to apply a saved theme, and the page waits for it: keep it small, with no `import` or `export` (ADR 0052 amendment). | build |
| `tac.scriptSources` | For each third-party script in `tac.scripts`, its `package`, `version`, `license` and pinned `sha256`. The file stays in `client/shared/` and is listed in both settings (`YC1365`); bytes that do not match the pinned SHA-256 fail with `YC1403`. | build |
| `tac.styleSources` | The kind of each style in `tac.styles`: `{"kind": "foundation"}` for the project's own foundation styles, or `{"kind": "vendor", ...}` with the same `package`, `version`, `license` and `sha256` as a script source. | build |
| `tac.browserApis` | The browser APIs that need the user's consent and that services may use: any of `blobs`, `camera`, `clipboard`, `crypto`, `files`, `geolocation`, `locks`, `microphone`, `notifications`, `passkeys`, `peers`, `persistentStorage`, `preferenceStrings`, `push`, `screen` and `share`, each once. Any other name stops the build (`YC1601`); the page refuses an API that is not listed (ADR 0065). | build, browser |
| `tac.peers` | The STUN and TURN servers of peer connections (ADR 0140): `iceServers`, at most 8 entries such as `stun:turn.example.com:3478`, `turn:turn.example.com:3478?transport=udp` or `turns:turn.example.com:5349`, each host also in `tac.outgoing.hosts` (except `localhost` and loopback addresses); and `relayOnly` (default `false`), which sends all traffic through the TURN relay and needs a `turn:` or `turns:` entry. There are no default servers. It needs `peers` in `tac.browserApis`; a wrong entry stops the build (`YC1601`). TURN credentials are not set here: services pass them to `Peers.open`. | build, browser |
| `tac.storage.blobs` | The quota of the blob store (ADR 0134): `maxBytes` for all blobs (default 536870912, 512 MiB) and `maxBlobBytes` for one blob (default 67108864, 64 MiB, or `maxBytes` when that is smaller), in bytes. `maxBlobBytes` from 1 to `maxBytes`, and `maxBytes` at most 1 PiB, or the build stops (`YC1601`). A save over a limit fails with `BlobFailed` reason `quota` or `size`; KWYCKR never removes a blob by itself. | build, browser |
| `tac.mount` | A path prefix such as `/chat` for a page app of a bigger site. Its pages keep their full addresses (`client/pages/_id` is `/chat/_id`), and its runtime, services and shared files are written under the prefix. A mounted app writes no service worker, web app manifest, site map, robots file or site association; it cannot grant `push` or declare `tac.application.links` or `tac.sitemap`, and it is not built alone for a native target (`KW1601` or `YC1601`, ADR 0138). | build |
| `tac.apps` | In the shell, the app at `/`: the site's page apps by prefix, with each app's project folder relative to the shell's folder, such as `{"/chat": "../chat"}`. `yckr --kw bundle` builds the shell and every app into one site with one service worker and one web app manifest; `yckr --kw bundle --shell-only` builds only the shell for separate deploys. Both write `/.tachyon/apps.json`. A bad prefix or folder, a prefix inside another, a shell page under an app prefix, an app whose `tac.mount` differs, or a native target stops the build (`KW1601`, ADR 0139). | build |
| `tac.media` | Call settings for phone apps (ADR 0129): `background` (default `false`) keeps call audio running when the app leaves the screen (iOS `UIBackgroundModes` `audio`; an Android foreground service of type `microphone`, and `camera` when granted), and `callNotice` (1 to 100 characters) is the text of Android's ongoing call notification, required on Android when `background` is true (`YC1601`). `Media.callActive(on, title)` starts and stops the call audio. | build, native |
| `tac.include` | Folders of shared client code, relative to the project folder, such as `["../kit"]`. Each folder has the app's client layout (`client/components`, `client/shared`, `client/services`, `client/entities`, `client/models` and the other client folders) and no pages or server code. The build adds their files to the app as if they were its own. A file that the app and a folder both have, a folder inside the project, or more than 8 folders stops the build (`YC1601`, ADR 0144). | build |
| `tac.layout` | In the shell, the app at `/`: the tag of the layout component, such as `"app-shell"`. Its template holds exactly one `<outlet />`; every page of the shell, and every page app in the one-bundle form, renders inside it. A page with `<outlet />`, a layout without exactly one outlet, an unknown component, or a page app with `tac.layout` stops the build (`KW1601`, ADR 0145). In such a document, same-origin links swap the outlet without a reload (ADR 0146). The build also writes the shell plan to `/.tachyon/shell.json`; a page app deployed apart from the shell reads it at start-up and renders inside the shell (ADR 0147). | build |
| `tac.elements` | The components that the build also exports as custom elements, such as `["shop-counter"]`. A name without a hyphen, or a name that is not a component, stops the build (`KW1358`, ADR 0086). | build |
| `tac.application.menus` | The native File, View and Help menu items. An item's action names a client Rust application service, its method and an optional event model (`KW1370`, ADR 0097). On iOS and Android route items are adapted: the iPad menu bar and iPhone keyboard shortcuts, and an Android app bar overflow menu with Ctrl shortcuts. Action items are enabled only while the page listens for their event. | native |
| `tac.application.tray` | A tray icon on macOS, Windows and Linux: a PNG `icon` in the client bundle, an optional `tooltip`, `template`, `items` shaped like menu items without a `shortcut`, `closeHidesWindow`, `dock` and `window` (a page in a small window at the icon, on macOS; ADR 0152). The host adds Open and Quit. A Rust application service changes the title, the tooltip and the icon while the app runs, through `TrayItem` (ADR 0153). The value may also be a list of 1 to 16 items, each with its own `id`; a missing or repeated id stops the build (`YC1601`). A service picks one with `tray.named("<id>")` and hides or shows it with `set_visible` (ADR 0155). iOS and Android refuse it (`KW1601`, ADR 0107). | native |
| `tac.python` | `{"runtime": "pyodide-314.0.7", "profile": "offline"}` turns on Python services on the web. Any other value stops the build. `yckr --kw init` and `yckr --kw add language client py` write it (ADR 0093). | build |
| `tac.go.compiler` | `"tinygo"` or `"go"`: the compiler for Go web services. Without it, a release build tries TinyGo first and falls back to Go. | build |
| `tac.dotnet.aot` | `true` compiles C# and F# web services ahead of time in a release build: faster for heavy computing, but a larger download. | build |
| `tac.budgets.script`, `tac.budgets.webassembly`, `tac.budgets.check` | The size budget of every route in kilobytes: 200 for scripts and 3584 for WebAssembly unless set. Unless `script` is set, a route that loads more than one web runtime gets a measured allowance for each runtime after the largest one (ADR 0100). `check: false` turns the budget check (`KW1337`) off. | build |
| `tac.frames.files` | The `@FileAnswer` names whose answers a page of the same site may show in a frame, such as `["documents"]`. Empty unless set: every answer refuses all frames (`X-Frame-Options: DENY`, `frame-ancestors 'none'`). A listed answer gets `X-Frame-Options: SAMEORIGIN` and `frame-ancestors 'self'` only when the page server forwards it to the backend, its route method has `@FileAnswer` with a listed name, and it is sent `Content-Disposition: inline`. Pages, other backend answers, sockets, event streams and attachments keep `DENY`. A `DENY` or a `frame-ancestors` rule that the backend sets itself is kept. Only the same origin may frame; there is no host list. The page needs nothing more: its policy's `default-src 'self'` already lets it frame its own site. List only stores of passive files (PDF, images, media, plain text); the backend must send active files (HTML, SVG, XML, scripts) as attachments (ADR 0160). | serve |
| `tac.cache` | Up to 64 `{ "path", "policy" }` rules for the service worker; `policy` is `cache-first`, `network-first` or `no-store`, and `*` in `path` matches the rest of a path. The worker never sees a read on another origin, and a native app has no worker, so with `tac.yon.origin` set the pages of every build apply the same rules to Server reads at that origin themselves and keep them in Cache Storage (`tachyon-yon-reads`), which macOS, Windows and Linux keep on disk. On iOS the kept reads last only while the app runs (not yet proven by a clean rerun), and on Android a read kept just before the system stops the app may be lost. | build |
| `tac.metadata` | `defaults` and `routes`: page head values (`title`, `description`, `canonical`, `image`, `siteName`, `lang`, `noindex`, `keywords`, `author`, `languages`). `routes` is keyed by route, such as `/docs/_topic`; each page gets its route entry over the defaults. A `title` may hold the value of a path part by its name, such as `{topic} \| Docs` for `/docs/_topic`: the page fills it in from its address, a service that sets the title wins, and the HTML file holds the `defaults` title. A name that the route does not have stops the build (`KW1601`). `keywords` is a list of texts. `languages` maps a language tag to the address of the same page in that language, such as `{ "fr": "/fr/about" }`; it is allowed only in `routes`, and each entry becomes a `<link rel="alternate" hreflang>` tag. | build |
| `tac.nativeViews.enabled` | `false` turns native views off: a macOS app then shows the HTML inside `<native-view>`. Without the member, a macOS app draws its native views (ADR 0150). The other targets always show the HTML. | build, native |
| `tac.html` | `attributes`: up to 16 fixed attributes for the `<html>` element of every page, such as `{ "attributes": [{ "name": "w-theme", "value": "auto" }] }` for a component library that reads its theme there. The page has them before any script runs, also with scripts off. A name has at most 64 lowercase letters, digits and hyphens, starts with a letter, does not start with `on`, and holds a hyphen; only `class`, `dir`, `id` and `translate` need no hyphen. So an event attribute and `style` are refused, and `lang` stays in `tac.metadata`. A value is text of at most 256 bytes, without control characters and without a script address (`javascript:`, `vbscript:` or `data:text/html`); the build escapes it. A name appears once. Anything else stops the build (`KW1601`, or `YC2010` for a control character). A script may change an attribute later. A page app (`tac.apps`) has its own list. | build |
| `tac.viewportFit` | `"auto"`, `"contain"` or `"cover"`: how a page fits a screen with a cutout, such as a phone with a notch. `cover` and `contain` add `viewport-fit` to the viewport tag of every page. With `cover`, keep content out of the cutout with the CSS `env(safe-area-inset-*)` values. | build |
| `tac.sitemap` | For a page route with one path variable, the values to list: `{ "data": "/shared/data/items.json", "values": "/items", "field": "id" }`. `values` is a JSON pointer to a list; `field` picks a member of each listed object. | build |
| `tac.outgoing.hosts` | The hosts that page code may send requests to, such as `["api.example.com", "*.cdn.example.com"]`: names without scheme or port. The build refuses a request to another host (`YC1326`), and the page's `connect-src` allows only these hosts, on the web server and in every native host (ADR 0068). A native build refuses an entry that is not a host name (`YC1601`), and an Android build asks for network access only when the list names a host. | build, browser, native |
| `tac.outgoing.credentials` | `"omit"` (the default) or `"same-origin"`. With `"same-origin"`, the requests that pages and Client services send to the page's own origin carry its cookies, and the browser keeps the cookies of the answers, so an `HttpOnly` session cookie works: `{"tac": {"outgoing": {"credentials": "same-origin"}}}`. Requests to any other origin, such as `tac.yon.origin` or a name in `tac.yon.origins`, never carry cookies. A `@Cached` GET is a public read and never carries cookies either (ADR 0087), so do not mark a read as `@Cached` when its answer belongs to one person. The build writes `<meta name="request-credentials" content="same-origin">` into every page. With `"omit"` the pages stay as they were. Any other value stops the build (`KW1601`). In a native app it has no effect, because the pages of the app are not on the origin of a server; sign in there with a header. The server must protect its routes that change data against requests from other sites, for example with `SameSite` cookies. | build, browser |
| `tac.yon.origin` | The origin of the Server that the pages call, such as `https://api.example.com`: `https://`, a lowercase host and an optional port, with no path, trailing slash or user info. `http://` is allowed only for a local Server (`localhost`, a name under `.localhost`, or a loopback IP address, such as `http://localhost:8080`). Any other value stops the build (`YC1601`). The build writes `<meta name="tachyon-yon-origin">` into every page, and Client exchanges, `TacBrowserHttp` and the event bus (streams, topic streams and sockets) send route paths such as `/api/notes` to this origin over CORS, without cookies. The page's `connect-src` also allows it and its `wss://` form, on the web server and in every native host. A native app needs it to reach the Server: without it, a native build with `client/remotes` stops (`YC1601`) and one with Server routes prints an offline-only note. Linked services send their `HTTPClient` requests to this origin too: Swift and Rust on macOS and iOS, Kotlin and Rust on Android, Rust and C# on Windows, and Rust on Linux. On Android a local `http` origin may use cleartext to that one host only. List the app origin in `server.origins` (ADR 0103). | build, browser, native |
| `tac.yon.origins` | Named origins of other servers that an `@HTTPClient({"origin": "<name>"})` reaches, such as `{"realtime": "https://rt.example.com"}`. At most 8 names; a name starts with a lowercase letter and has at most 32 lowercase letters, digits and dashes. Each value follows the `tac.yon.origin` rule. A named origin's host must also be in `tac.outgoing.hosts`, unless it is local. The build writes `<meta name="tachyon-yon-origins">` into every page and adds each origin, with its port, to `connect-src` as `https` and `wss` on the web server and in every native host. A native release build refuses a local named origin (`KW1601`). `tac.yon.origin` is optional when this member is set. See ADR 0123. | build, browser, native |
| `tac.cohesion.check` | `false` turns off the cohesion check (`YC1314`, ADR 0063) for Client services. Use it only while you migrate. | build |
| `tac.duplication.check` | `false` turns off the duplication check (`YC1315`, ADR 0064) for Client code. Use it only while you migrate. | build |
| `tac.implicitmembers.suggest` | `true` turns on suggestions (`YC1362`) to drop a receiver such as `this.` that the language does not need before a class member. Off by default. Keep a receiver when a local name hides the member, inside a closure, and in a Dart constructor parameter such as `this.name`. This is a build setting, not service configuration. | build, migrate |
| `tac.dependencies.check`, `tac.names.check`, `tac.signatures.check`, `tac.constants.check`, `tac.visibility.check`, `tac.types.check` | `false` turns off one design rule (`YC1327` to `YC1330`, ADR 0069; `YC1333`, ADR 0071; `YC1356`, ADR 0079, off until set to `true`) for Client code: dependencies point down, plain-English names, small signatures, named values. Use them only while you migrate. | build |
| `tac.tests.check` | `false` turns off the test-case rule (`YC1339`) for Client code. Use it only while you migrate. | build |
| `tac.accessibility.check` | `false` turns off the accessible-view check (`KW1336`, ADR 0074). Use it only while you migrate. | build |
| `tac.simplify.suggest` | `false` hides the simpler-form suggestions for Client code. | build |
| `tac.names.words` | Words of your domain, such as a brand or a product name, that Client names may use (`YC1328`, ADR 0069), for example `["fylo"]`. Lowercase. | build |

### Each member on each target

Each member above is honored, run owed, adapted, not applied, refused or not
applicable on each of the six targets (Web, macOS, Windows, Linux, iOS,
Android). Run owed means the target supports the member in code, but the run
that proves it on that target has not happened yet; the table names that run.
Not applied means the target does not use the member yet. A build prints one
`Note:` line for each declared member that its target adapts, does not apply,
does not use, or has not run yet, and stops with an error code for each declared
member that its target refuses.
It prints nothing for a member that the manifest does not declare. Run
`yckr --kw bundle --explain-targets` (optionally with `--target ios` or a
comma list) to print the whole list for your project; each declared member is
marked `(declared)`. The list is one table,
`crates/kwyckr/src/native/target_support.json` (ADR 0102), and the
website shows it as one tab per target.

### Signing a release package

`yckr --kw bundle --target android --release` builds a signed APK and Android
App Bundle (`.aab`) next to each other in `dist/android/<Name>/`, and
`yckr --kw bundle --target macos --release` builds a signed, notarized
`dist/macos/<Name>.dmg`, and `yckr --kw bundle --target ios --release` builds
`dist/ios/<Name>.ipa` for App Store Connect (ADR 0104).
`yckr --kw bundle --target linux --release` builds an AppImage and a `.deb` in
`dist/linux/`; they use the system's GTK 4 and WebKitGTK 6, and their version
is `tac.application.version`, which must then start with a digit.
`yckr --kw bundle --target windows --release` builds a signed MSIX package,
`dist/windows/<Name>/<Name>.msix`, next to the app folder it was packed from.
Signing settings come from three places:

- Public app IDs go in the `native` object of `client/manifest.json`, such as
  `{"native": {"apple": {"teamId": "A1B2C3D4E5"}}}`. They are public anyway:
  the web build writes them into the `.well-known` files.
- Machine items go in the `signing` object of `application.local.json`.
  `kwyckr` reads the nearest `application.local.json`, starting in the project
  folder and going up. A relative path in it is read from the folder of that
  file. It holds settings for one machine, so keep it out of version control.
  It can also hold a `toolchains` object.
- Passwords stay in environment variables of the build machine. The
  keychain holds the Apple certificates.

For example, `application.local.json`:

```json
{
  "signing": {
    "apple": { "notaryProfile": "my-notary" },
    "android": { "keystore": "keys/upload.p12", "keyAlias": "upload" }
  }
}
```

Android:

| Setting | Value |
| --- | --- |
| `signing.android.keystore` in `application.local.json` | The keystore file (`.jks` or `.p12`). |
| `signing.android.keystorePasswordFile` in `application.local.json` | A text file that holds the keystore password. Keep it outside the project; a file inside the project folder is refused. |
| `signing.android.keyAlias` in `application.local.json` | The alias of the upload key in the keystore. |
| `signing.android.keyPasswordFile` in `application.local.json` | Optional. A text file, outside the project, that holds the key's own password; the keystore password file is used when it is not set. |

A release build stops with `KW1605` before Gradle runs when one of the first
three is missing, the keystore or a password file is not a file, or a
password file is inside the project folder. `yckr --kw` passes the keystore,
the alias and the paths of the password files to the staged Gradle project,
and Gradle reads the passwords from those files; `yckr --kw` never reads or
prints the Android passwords.

macOS:

| Setting | Value |
| --- | --- |
| `native.apple.teamId` in `client/manifest.json` | The Apple Developer team ID, 10 capital letters and digits. `kwyckr` signs with the keychain's Developer ID Application certificate for this team. |
| `signing.apple.notaryProfile` in `application.local.json` | The name of a `notarytool` keychain profile, made once with `xcrun notarytool store-credentials`. |
| `signing.macos.identity` in `application.local.json` | Optional. The certificate to sign with, by name or SHA-1 hash, when the keychain holds more than one for the team. `-` signs ad hoc and skips notarization: the `.dmg` then opens only on the build Mac. |
| `signing.macos.provisioningProfile` in `application.local.json` | Optional. A Developer ID `.provisionprofile` file for `tac.application.id` with the Associated Domains capability. When `tac.application.links` lists `hosts`, `kwyckr` embeds it and signs the app with an `applinks:` entry per host. It needs a Developer ID signature, not `-`. |

The app and its helpers are signed with the hardened runtime. Their
entitlements come from the manifest: a `geolocation` grant in
`tac.browserApis` adds `com.apple.security.personal-information.location`.
The `.dmg` is signed, notarized, stapled and checked with `spctl`. A release
build stops with `KW1605` before anything is built when a setting is missing
or the team ID is malformed, and before signing when the keychain holds no
certificate for the team, or several, or when the provisioning profile is not
a file, belongs to another team, does not cover the app ID or lacks the
Associated Domains capability.

Linux packages are not signed by `kwyckr`. Two optional settings shape them:

| Setting | Value |
| --- | --- |
| `native.linux.maintainer` in `client/manifest.json` | The `.deb` `Maintainer` field, such as `Ada Lovelace <ada@example.com>`. The app's name when not set. |
| `signing.linux.appImageRuntime` in `application.local.json` | A local AppImage type 2 runtime file. Without it, `kwyckr` downloads the runtime it pins once into its runtime cache and checks its SHA-256. |

iOS builds for a physical iPhone or iPad with `--device` (a development or ad
hoc profile; `dist/ios/<Name>.app` and `<Name>.ipa`) or for App Store Connect
and TestFlight with `--release` (an App Store profile; `<Name>.ipa`). Both run
on a Mac with Xcode and read `native.apple.teamId`, shared with macOS, and:

| Setting | Value |
| --- | --- |
| `signing.ios.provisioningProfile` in `application.local.json` | The `.mobileprovision` file for `tac.application.id`. |
| `signing.ios.identity` in `application.local.json` | Optional. A certificate name or SHA-1 from the keychain. Without it, `kwyckr` signs with the one keychain certificate that the profile names. |

Both builds stop with `KW1605` before anything is built when a setting is
missing or the profile is not a file, and before compiling when the profile
belongs to another team, does not cover the app ID, or is the wrong kind for
the build. A `--release` build also needs an opaque PNG or JPEG icon in
`icons`, which `kwyckr` scales to 1024x1024 for the asset catalog (`KW1601`
otherwise). When `tac.application.links` lists `hosts`, both builds sign them
as associated domains, so the profile's app ID needs the Associated Domains
capability (`KW1605` otherwise). Uploading the `.ipa` (with Transporter or
`xcrun altool`) is up to you.

To run a development build in a chosen iOS simulator, pass its name or UDID:
`kwyckr preview --target ios --simulator "iPhone 17"`. Without
`--simulator`, `kwyckr` uses the booted simulator.

Windows:

The package is signed with one certificate, from a file or from the
certificate store.

| Setting | Value |
| --- | --- |
| `signing.windows.certificate` in `application.local.json` | The code-signing certificate as a `.pfx` file. |
| `signing.windows.certificatePasswordFile` in `application.local.json` | Optional. A text file, outside the project, that holds the `.pfx` file's password. A file inside the project folder is refused. |
| `signing.windows.thumbprint` in `application.local.json` | Instead of a file: the SHA-1 thumbprint of a certificate in the current user's certificate store, such as one on a hardware token. |
| `native.windows.publisher` in `client/manifest.json` | The certificate's subject, exactly as the certificate states it, such as `CN=Contoso Ltd, O=Contoso Ltd, C=US`. It becomes the package publisher, which Windows requires to match the certificate. |
| `signing.windows.timestampUrl` in `application.local.json` | Optional. An `http://` or `https://` timestamp server, so the signature stays valid after the certificate expires. |

A Windows release build stops with `KW1605` before the host is compiled when
the publisher is missing, when neither or both of the certificate file and
thumbprint are set, or when the file does not exist. The package name is
`tac.application.id`, the version is `tac.application.version` with
`tac.application.build` as its fourth number, and the tiles come from the PNG
`icons`. Build it from a Visual Studio developer prompt, which puts the
Windows SDK's `makeappx.exe` and `signtool.exe` on `PATH`. To install a package
signed with a self-signed test certificate, the certificate must first be
trusted on that machine (for example in `Cert:\LocalMachine\TrustedPeople`).

### Links to the app

`tac.application.links` declares the links that open a native app (ADR 0106).
Verified web links also need the app's public signing IDs. `kwyckr` reads them
from the `native` object of `client/manifest.json`:

| Setting | Value |
| --- | --- |
| `native.apple.teamId` | Your Apple Developer team ID: 10 uppercase letters and digits. With `hosts` listed, the web build writes `/.well-known/apple-app-site-association` for the app ID `<team>.<tac.application.id>`, and an iOS build writes `TachyonHost.entitlements` with an `applinks:` entry per host. A simulator build links these entitlements into the app's executable (`__TEXT,__entitlements`), as Xcode does, because the simulator refuses an ad hoc signature that carries them; a `--device` or `--release` build signs with them. |
| `native.android.certificateSha256` | The SHA-256 fingerprints of your Android signing certificates, as one string with commas between them, each 32 hexadecimal pairs joined by `:` (`keytool -list -v` prints them). With `hosts` and `tac.origin` set, the web build writes `/.well-known/assetlinks.json` for the app's package name. |
| `native.windows.publisher` | The subject of the certificate that signs the MSIX package (see "Windows" above). With `hosts` listed, the web build writes `/.well-known/windows-app-web-link` for the package family name: the package name from `tac.application.id`, `_`, and the publisher ID Windows derives from this subject. A `--release` package declares each host as an app URI handler. |

A malformed value stops the build with `KW1601`. Without them, the web build
prints a note and writes nothing for that platform. Each host must serve the
file at its own `https` origin. KWYCKR's server sends
`apple-app-site-association` and `windows-app-web-link` as
`application/octet-stream`; when another server or CDN serves the web build,
send them as `application/json`.

On macOS, universal links to the hosts open only a `--release` build signed
with a Developer ID certificate and `signing.macos.provisioningProfile`. On
Windows they open only the installed `--release` package, and only when the
shell launches the link (from another app, Run or `start`); a link clicked in
Edge or another browser stays in the browser.

### `server/application.json`

This file is the Server configuration. The file itself is the `yon` namespace:
its members are `yon.*` paths, with no root key. KYCKR reads `server`,
`datasource`, `redis`, `topics`, `outgoing`, `cohesion`, `duplication`, `dependencies`, `names`, `signatures`, `constants`, `visibility`, `types`, `tests`, `simplify` and `implicitmembers`. Every other member belongs to the application. A
profile file has the same shape. `server` is a closed set: it holds only
`host`, `port`, `hosts`, `origins`, `proxies`, `environment`, `maxbody` and
`workers`, and any other member stops the server with "yon.server supports
only host, port, hosts, origins, proxies, environment, maxbody and workers."

| Path | Meaning |
| --- | --- |
| `server.host` | The address that `yckr --kw --k serve` and `yckr --k serve --production` bind. `127.0.0.1` unless set. `localhost` or a name under `.localhost`, such as `shop.localhost`, binds `127.0.0.1` and the ready line prints the name (ADR 0094). An address that is not loopback also needs `--allow-non-loopback`. `--host` overrides it. |
| `server.hosts` | Extra `Host` names a loopback server answers, such as `["preview.example.com", "*.tunnel.example"]`: names without scheme, port or path. Localhost names, IP addresses and the `tac.origin` host are always answered; other names get `403` with `KW1366`. With `--allow-non-loopback`, the `Host` check runs only when this list is set (ADR 0094). |
| `server.origins` | The app origins that may call the Server from another origin, such as `["tachyon-app://bundle", "https://appassets.tachyon.local", "https://app.example.com"]`: each written exactly as `scheme://host[:port]`, with no path. `*`, `null`, a path, a trailing slash, user info and an uppercase host are refused with `YC2010`. A request whose `Origin` is listed gets CORS answers: a preflight gets `204` before any route, and every response gets `Access-Control-Allow-Origin` with that origin, never `Access-Control-Allow-Credentials`. When the list is set, every response carries `Vary: Origin`. A listed origin may also open a socket. Other origins get no CORS headers, and the `Host` check still runs first. `yckr --kw init` and `yckr --kw add target` write the fixed origins of native targets: macOS and iOS `tachyon-app://bundle`, Android `https://appassets.tachyon.local`, Windows `https://tachyon.local` and Linux `tachyon://app` (ADR 0103). |
| `server.proxies` | The reverse proxies whose forwarding headers count, as IP addresses or CIDR ranges such as `["10.0.0.0/8", "192.0.2.10"]`; a host name is refused. Empty by default, so the Server removes `Forwarded`, `X-Forwarded-*` and `X-Real-IP` from every other peer and writes the real client address. From a listed proxy it keeps them, appends its own hop and sets `X-Real-IP` to the nearest address that is not a listed proxy. A listed proxy must itself remove or replace names such as `X-Forwarded-User` that its clients send. The underscore forms, such as `X_Forwarded_User` and `X_Real_IP`, are removed from every peer (ADR 0096). |
| `server.environment` | The environment variables of `yckr` that handler processes may see, beyond the baseline (`PATH`, `LANG`, `LC_ALL` and `TMPDIR` on Unix). Each entry is a name, such as `HOME`, or a prefix pattern that ends in `*`, such as `HD_*` or `AWS_*`. Empty by default. `*` alone is refused, and so is any entry that names or covers YCKR's own variables (`TAC_*`, `TACHYON_*`, `YON_*`, `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY`, `NODE_USE_ENV_PROXY`), with `YC2010`. Every Server language, Gateway command and relay program gets the same list. See [Environment variables for handlers](#environment-variables-for-handlers). |
| `server.workers` | `true` or `false`. `true` unless set. `false` stops `yckr --k serve --production` from running the scheduled workers under `server/workers` (`@Schedule` and `.yckrrc.workers`), for a host such as AWS Lambda where an outside scheduler calls the routes instead. See [Scheduled workers](#scheduled-workers) (ADR 0148). |
| `server.port` | Port, 0 to 65535. `8080` unless set. 0 picks a free port. `--port` overrides it. |
| `datasource.driver` | `postgresql`, `mysql`, `mariadb`, `sqlserver`, `sqlite` or `fylo`. |
| `datasource.url` | The database location, without credentials: `postgresql://db:5432/catalog`, `sqlite:///var/lib/catalog.db`, `sqlite::memory:`, or an absolute BYCKR root. |
| `datasource.timeout` | BYCKR only: the store-time budget in milliseconds of one handler answer (only the time while its store calls run counts, not outbound HTTP or other work between them), a whole number from 1000 to 60000. Default 5000. The first page of a scroll keeps 30 seconds. Under `yckr --kw --k test`, each store call has its own deadline. |
| `datasource.slowcall` | The time in milliseconds after which a store call of a Server handler writes a `handler.storage_slow` line to the standard error of `yckr`, a whole number from 1 to 60000. Default 1000. Every driver, and Redis commands too (ADR 0128, amendment 4). |
| `datasource.startup` | BYCKR only: the extra time in milliseconds that start-up requests may take beyond `timeout`, per handler answer in all, a whole number from 1000 to 120000. Default 20000. After each start of a BYCKR process, the first request for each collection or topic is a start-up request (ADR 0128, amendment 4). Keep `timeout` plus `startup` below the request limit of the platform, such as a Lambda function's timeout. |
| `datasource.logcalls` | `true` writes a `handler.storage_call` line for every store call that is not slow. Default `false`. For debugging only. |
| `datasource.username`, `datasource.password` | The database user and password. The password must be a placeholder, such as `"${DATABASE_PASSWORD}"`; the user may be one too (see [Secret placeholders](#secret-placeholders)). SQLite and BYCKR take neither. |
| `datasource.tls.ca` | Absolute path of a CA (certificate authority) certificate to trust. |
| `redis.url` | `redis://`, or `rediss://` for TLS. |
| `redis.username`, `redis.password` | The Redis user and password. The password must be a placeholder, such as `"${REDIS_PASSWORD}"`; the user may be one too. |
| `topics.directory` | The folder of the topic logs (ADR 0061). `data/topics` unless set. A plain path inside the project, such as `storage/events`, or an absolute path with no symbolic link in it. A path with `..`, a path inside `.tachyon`, and a folder that a symbolic link leads out of the project stop the server (`KY1303`). |
| `outgoing.hosts` | The hosts that Server code may send requests to (`yon.outgoing.hosts`), such as `["api.example.com"]`: names without scheme or port, or `*.example.com`. The build refuses a request to another host (`YC1326`), and at run time handler processes send their requests through a local guard that answers 403 to other hosts. With no list, every outgoing request is refused (ADR 0068). |
| `outgoing.private` | Lets a listed name reach a service on a private network (`yon.outgoing.private`), such as a container name on a Docker network: `[{"host": "keycloak", "networks": ["172.16.0.0/12"]}]`. Each entry has only `host`, one exact name that is also in `outgoing.hosts` (no wildcard, IP address or localhost name), and `networks`, IP addresses or CIDR ranges inside `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `100.64.0.0/10` or `fc00::/7`. The guard then connects the name to the addresses it resolves inside those networks, and to public addresses. Loopback, link-local (`169.254.169.254` included) and the metadata addresses `100.100.100.200` and `fd00:ec2::254` stay refused for every name. A bad entry stops the server with `YC2010`. Empty by default, so every private address of a name is refused (ADR 0094, amendment of 2026-11-11). |
| `cohesion.check` | `false` turns off the cohesion check (`YC1314`, ADR 0063) for Server services and controllers. Use it only while you migrate. |
| `duplication.check` | `false` turns off the duplication check (`YC1315`, ADR 0064) for Server code. Use it only while you migrate. |
| `implicitmembers.suggest` | `true` turns on suggestions (`YC1362`) to drop a receiver such as `this.` that the language does not need before a class member in Server code. Off by default. Keep a receiver when a local name hides the member or the code is in a nested scope. |
| `dependencies.check`, `names.check`, `signatures.check`, `constants.check`, `visibility.check`, `types.check` | `false` turns off one design rule (`YC1327` to `YC1330`, ADR 0069; `YC1333`, ADR 0071; `YC1356`, ADR 0079, off until set to `true`) for Server code. Use them only while you migrate. |
| `tests.check` | `false` turns off the test-case rule (`YC1339`) for Server code. Use it only while you migrate. |
| `simplify.suggest` | `false` hides the simpler-form suggestions for Server code. |
| `names.words` | Words of your domain that Server names may use (`YC1328`, ADR 0069), for example `["fylo"]`. Lowercase. |
| anything else | The application's own settings. For example, `catalog.page.size` is the path `yon.catalog.page.size`, and an annotation may write it as `YON_CATALOG_PAGE_SIZE`. |

Keys use lowercase letters and digits. A file holds at most 128 keys, 16
levels and 64 KiB.

## Secrets and validation

### Which secrets are allowed

- A secret in `.env` has any uppercase name, such as `DATABASE_PASSWORD`. It
  reaches the Server only where a `${NAME}` placeholder names it.
- `yckr --k serve --production` stops with `YC2010` on a name in `.env` that
  has another form, such as `database_url`, or that is reserved for the
  Server's own endpoint, transport, runtime or isolation, such as `YON_PORT`,
  `YON_HOST` or `YON_SKIP_BUNDLE`. `yckr --kw migrate check` lists each one
  (`environment.env_name`) with the name or setting to use instead, and
  `yckr --kw migrate fix --write` renames them in `.env.example` only.
- Treat everything that goes to a browser or a native client as public.
- Application JSON refuses a plain value under a recognized credential key, and
  a URL that contains credentials. Both must be a placeholder. The recognized
  keys are: password, passwd, secret/secrets,
  token/tokens, credential/credentials, privatekey, signingkey, apikey,
  accesskey, clientsecret and private/signing/api/access.key.
- KYCKR cannot recognize every unusual secret name by its spelling.
  Developers must still write a placeholder for those values.

### How KYCKR reads `.env`

The dotenv reader accepts:

- bounded literal assignments;
- blank lines;
- full-line comments that start with #.

Parsing rules:

- It trims whitespace around values.
- It removes matching single or double quotes. It does not process escapes.
- An unquoted # is literal data. It does not start an inline comment.
- It does not run a shell, run an export command, interpolate variables, read
  multiline secrets or change the process environment.
- A name appears once, and the file holds at most 128 names.
- Reserved supervisor names and deployment-policy names cannot be secret
  assignments.

### Environment variables for handlers

The Server clears the environment of every handler process. A handler sees only
the baseline and the names that `server.environment` lists, so configuration,
not code, decides what a handler can read. Use it for cloud SDKs and tools that
read their credentials from the environment:

```json
{
  "server": {
    "environment": ["HOME", "AWS_*", "HD_*"]
  }
}
```

With this list, `AWS_ACCESS_KEY_ID` and `HD_REGION` reach handlers in every
Server language as ordinary environment variables (`process.env`, `os.environ`,
`os.Getenv`, `System.getenv` and so on). `OTHER_SECRET` does not. Values stay
in the environment of `yckr`: they are never written to the configuration, to
logs or to diagnostics. A refused entry names the entry, never a value.
Settings that belong to the application itself, such as a database password,
do not go in this list. Name them with a placeholder in
`server/application.json`; they reach handlers through the configuration
snapshot.

### Request body limit

A Server route reads at most 1 MiB of request body. `server.maxbody` raises
that limit for every route, up to 12 MiB (12582912 bytes), for example for
mail or file uploads:

```json
{
  "server": {
    "maxbody": 12582912
  }
}
```

A larger body gets `413 Payload Too Large`. KYCKR reads up to 16 MiB of
the body before it answers, so a client that is still sending sees the 413
instead of a broken connection. The 12 MiB ceiling leaves room in the 16 MiB
message that carries a request to its handler (ADR 0003).

### Scheduled workers

`yckr --k serve --production` runs every worker under `server/workers` on its
schedule. On a host that has its own scheduler, such as AWS Lambda with
EventBridge, the outside scheduler already calls the routes that do this work,
so the workers inside the function would run the same work a second time. Turn
them off in the profile of that host only:

```json
{
  "server": {
    "workers": false
  }
}
```

Save it as, for example, `server/application.lambda.json` and select it with
`yckr --k serve --production --profile lambda`. Then:

- `yckr --k serve --production` starts no scheduled worker. It prints
  `Scheduled workers are off (yon.server.workers is false): <n> @Schedule
  worker(s) will not run.` on standard error.
- The build still checks every worker file.
- Topic deliveries and every route work as before.

Without the setting, or with `true`, every worker runs as before. A value that
is not `true` or `false`, such as the string `"false"`, stops
`yckr --k serve --production` with `YC2010` (ADR 0148). Make sure the outside
scheduler is set up before you turn the workers off: nothing else runs the
scheduled work.

### How YCKR validates JSON

JSON files reject:

- duplicate keys;
- a `yon` or `tac` root key;
- comments and trailing commas;
- invalid key segments;
- a plain value in a secret field;
- too large a size, depth or key count.

Inputs are limited to 64 KiB. The resolved transport is limited to 16 KiB.
Diagnostics and Debug output leave out values. Never log or return the private
resolved snapshot.

## Profiles and precedence

- `--profile <name>` selects the file `server/application.<name>.json`. No
  environment variable selects a profile.
- `--profile production,eu` selects two files. When both set a value, the later
  one wins.
- A profile file with a hyphen, such as `server/application-production.json`,
  is the old form. It stops the Server with `YC2010`; rename it to use a dot.
- The profile name is bounded and safe to use in a path.
- If you explicitly select a profile file and it is missing, the Server fails.
- Objects merge recursively. Arrays replace each other.

Endpoint precedence, from highest to lowest:

1. Explicit CLI --host / --port.
2. Selected profile value.
3. Base server/application.json.
4. Existing command default.

Other rules:

- Variables of the parent process, such as `YON_PORT`, never override a file
  setting. The Server reads one only when a `${NAME}` placeholder names it.
- No environment variable sets handler isolation or egress enforcement. The
  operator limits both with `--isolation-floor` and `--egress-floor`.
- Exposure on an address that is not loopback still requires
  --allow-non-loopback.
- The behavior context activates WhenProfile annotations explicitly. Selecting a
  file does not automatically switch the DI (dependency injection) container.

## Public Client and private Server snapshots

### Client: public

The Client configuration is the `tac` member of `client/manifest.json`.

- Discovery validates it with the same key rules as `server/application.json`.
  It also rejects names that look like secrets, in the same way.
- The build publishes the manifest at `/manifest.webmanifest`. It leaves out
  the build settings of `tac`. Every page links to the published manifest, so a
  browser can install the app from it.
- Web bundles and staged native bundles carry the same file.
- The manifest's own members (`name`, `icons`, `start_url`) belong to the
  browser. They are not configuration. Only `tac` binds.
- The KWYCKR members of `tac` in the field reference above (`origin`,
  `application`, `scripts`, `blockingScripts`, `styles`, `outgoing`, `budgets`, the `check` and
  `suggest` switches, `python`, `go`, `dotnet` and the others) are build
  settings. When KWYCKR checks the names and the size of your own settings, it
  leaves these members out.
- The published manifest leaves these members out, except `origin`, `outgoing`
  and `yon`, which a server reads from the built bundle. Your own values stay.
  A service that loads the manifest finds no other build setting in it. Never
  put private data in the manifest.
- No profile overlays it.
- Compilation never opens `.env` or a Server profile. It never publishes the
  `yon` namespace.
- A build succeeds without production credentials.
- Native packaging is not secret storage.

### Server: private

`server/application.json` and its profiles configure the Server only. If one of
them still has a `tac` section, the build stops with a message that names the
manifest. `yckr --kw migrate` also reports it.

### Loading public settings in a browser service

A browser service can load public JSON through a declarative client and then
bind it explicitly. Put this role in `client/remotes/SettingsClient.js`:

```javascript
@HTTPClient
class SettingsClient {
  @GetRequest("/manifest.webmanifest")
  async load() {}
}
```

- `NeedsAll` injects a `settingsClient` field into the browser
  service (`client/services/SettingsService.js`).
- `await this.settingsClient.load()` returns the published manifest.
- The manifest binds as it is, for
  `Behaviors.properties(PublicSettings, application)` or
  `Behaviors.values(PublicValues, application)`.
- Every name of your own inside `tac` must start with a lower-case letter and
  hold only lower-case letters and digits. With any other name, both calls
  fail with the code `configuration-properties`.
- Native services keep a platform loader that they own explicitly, or a public
  snapshot that is supplied to them.
- KWYCKR adds no implicit synchronous filesystem or network access. It adds no
  global Client dependency container.

Path and name rules:

- Client Setting paths must start with tac.
- Server paths must start with yon.
- Settings names a dotted lowercase property path without `tac.` or `yon.`,
  such as `catalog`.
- Settings takes only the path (and optional `names` renames). The class's
  instance fields are the settings: the declared type and initial value of a
  field give its type and default, and `@Min`/`@Max` on the field give its
  range. A field without an initial value is required. The property name is
  the field name in lowercase with a dot between its words, so `pageSize`
  reads `catalog.page.size`. Rust and Go fields have no initial values, so their
  defaults go in `"defaults":{...}`.
- Flat in-memory property maps that the caller supplies explicitly still work
  with adapters. They are not a way to write server/application.json.

### The Server snapshot at runtime

- Server startup reads the configuration and `.env` once, into a private
  snapshot that cannot change.
- Handlers, middleware and workers receive the snapshot as the reserved
  supervisor output `APPLICATION_JSON`.
- A value from the parent process cannot replace that output.
- The snapshot has no root key. A file with `"server":{"port":8080}` arrives as
  `{"server":{"port":8080}}`. The selected profile and the `.env` secrets are
  already merged in, and the server's host and port are filled in. When the
  configuration is empty, the variable is not set; read it as `{}`.
- The binding calls need the root key `yon`, because every path in
  `@Setting("${yon.server.port}")` starts with `yon.`. Put the snapshot below
  that key: `{ yon: JSON.parse(process.env.APPLICATION_JSON ?? '{}') }`.
- Pass that object to `Behaviors.properties`/`Behaviors.values` (in Go,
  `BehaviorsProperties[T]` and `BehaviorsValues[T]`, called with that object,
  with a `// @Settings` or `// @Setting` model). Code that reads a value by hand
  reads the snapshot without a root key, for example
  `settings["catalog"]["page"]["size"]`.
- Changes to Server settings, profiles or `.env` need a restart.
- A change to `client/manifest.json` reloads the Client. It does not replace the
  live private snapshot.

## Read and bind in every Server language

These nine alternatives use the same `server/application.json`. Each source
file owns one class and its imports. The empty `yon.<ext>` file marks the
route; its controller owns `GET`. The compiler composes the same-language
behavior-annotated files in `server/models/` without making them injectable.

Each endpoint returns only selected non-secret values, never the private
snapshot. `Setting` returns validated data; assigning that data to an instance
is an explicit step.

#### `server/application.json`

```json
{
  "server": {
    "host": "127.0.0.1",
    "port": 8080
  },
  "catalog": {
    "page": {
      "size": 20
    }
  }
}
```

### JavaScript

#### `server/models/CatalogSettings.js`

```js
@Settings({"path":"catalog"})
class CatalogSettings {
  @Min(1)
  @Max(100)
  pageSize = 20;
}
```

#### `server/models/Endpoint.js`

```js
class Endpoint {
  @Setting("${yon.server.port}")
  port;
  @Setting("${yon.redis.url:redis://127.0.0.1:6379}")
  redis;
}
```

#### `server/controllers/ConfigurationController.js`

```js
@RequestRoute("/configuration")
@Public
class ConfigurationController {
  @GetRoute
  getConfiguration() {
    const application = { yon: JSON.parse(process.env.APPLICATION_JSON ?? '{}') };
    const settings = Behaviors.properties(CatalogSettings, application);
    const endpoint = Behaviors.values(Endpoint, application);
    return { pageSize: settings.pageSize, port: endpoint.port };
  }
}
```

### TypeScript

#### `server/models/CatalogSettings.ts`

```ts
@Settings({"path":"catalog"})
class CatalogSettings {
  @Min(1)
  @Max(100)
  pageSize: integer = 20;
}
```

#### `server/models/Endpoint.ts`

```ts
class Endpoint {
  @Setting("${yon.server.port}")
  port!: number;
  @Setting("${yon.redis.url:redis://127.0.0.1:6379}")
  redis!: string;
}
```

#### `server/controllers/ConfigurationController.ts`

```ts
@RequestRoute("/configuration")
@Public
class ConfigurationController {
  @GetRoute
  getConfiguration() {
    const application = { yon: JSON.parse(process.env.APPLICATION_JSON ?? '{}') };
    const settings = Behaviors.properties(CatalogSettings, application);
    const endpoint = Behaviors.values(Endpoint, application);
    return { pageSize: settings.pageSize, port: endpoint.port };
  }
}
```

### Python

#### `server/models/CatalogSettings.py`

```py
from typing import Annotated
import json
import os

@settings({"path":"catalog"})
class CatalogSettings:
    pageSize: Annotated[int, min(1), max(100)] = 20
```

#### `server/models/Endpoint.py`

```py
from typing import Annotated
import json
import os

class Endpoint:
    port: Annotated[int, setting("${yon.server.port}")] = 0
    redis: Annotated[str, setting("${yon.redis.url:redis://127.0.0.1:6379}")] = ""
```

#### `server/controllers/ConfigurationController.py`

```py
import json
import os

@request_route("/configuration")
@public
class ConfigurationController:
    @get_route
    def get_configuration(self, request):
        application = {"yon": json.loads(os.environ.get("APPLICATION_JSON", "{}"))}
        settings = Behaviors.properties(CatalogSettings, application)
        endpoint = Behaviors.values(Endpoint, application)
        return {"pageSize": settings["pageSize"], "port": endpoint["port"]}
```

### PHP

#### `server/models/CatalogSettings.php`

```php
<?php

#[Settings({"path":"catalog"})]
class CatalogSettings {
    #[Min(1)]
    #[Max(100)]
    public int $pageSize = 20;
}
```

#### `server/models/Endpoint.php`

```php
<?php

class Endpoint {
    #[Setting('${yon.server.port}')]
    public int $port = 0;
    #[Setting('${yon.redis.url:redis://127.0.0.1:6379}')]
    public string $redis = '';
}
```

#### `server/controllers/ConfigurationController.php`

```php
<?php

#[RequestRoute("/configuration")]
#[Public]
class ConfigurationController {
    #[GetRoute]
    public function getConfiguration($request) {
        $applicationJson = getenv('APPLICATION_JSON') ?: '{}';
        $application = ['yon' => json_decode($applicationJson, true, 512, JSON_THROW_ON_ERROR)];
        $settings = Behaviors::properties(CatalogSettings::class, $application);
        $endpoint = Behaviors::values(Endpoint::class, $application);
        return ['pageSize' => $settings['pageSize'], 'port' => $endpoint['port']];
    }
}
```

### Java

#### `server/models/CatalogSettings.java`

```java
@Settings({"path":"catalog"})
class CatalogSettings {
    @Min(1)
    @Max(100)
    int pageSize = 20;
}
```

#### `server/models/Endpoint.java`

```java
class Endpoint {
    @Setting("${yon.server.port}")
    long port;
    @Setting("${yon.redis.url:redis://127.0.0.1:6379}")
    String redis;
}
```

#### `server/controllers/ConfigurationController.java`

```java
@RequestRoute("/configuration")
@Public
class ConfigurationController {
    @GetRoute
    Object getConfiguration() {
        var applicationJson = System.getenv("APPLICATION_JSON");
        var application = java.util.Map.of("yon", Json.parse(applicationJson));
        var settings = Behaviors.properties("CatalogSettings", application);
        var endpoint = Behaviors.values("Endpoint", application);
        return java.util.Map.of("pageSize", settings.get("pageSize"), "port", endpoint.get("port"));
    }
}
```

### Kotlin

#### `server/models/CatalogSettings.kt`

```kt
@Settings({"path":"catalog"})
class CatalogSettings {
    @Min(1)
    @Max(100)
    var pageSize: Int = 20
}
```

#### `server/models/Endpoint.kt`

```kt
class Endpoint {
    @Setting("${yon.server.port}")
    var port: Long = 0
    @Setting("${yon.redis.url:redis://127.0.0.1:6379}")
    var redis: String = ""
}
```

#### `server/controllers/ConfigurationController.kt`

```kt
@RequestRoute("/configuration")
@Public
class ConfigurationController {
    @GetRoute
    fun getConfiguration(): Any {
        val applicationJson = System.getenv("APPLICATION_JSON")
        val application = mapOf("yon" to Json.parse(applicationJson))
        val settings = Behaviors.properties("CatalogSettings", application)
        val endpoint = Behaviors.values("Endpoint", application)
        return mapOf("pageSize" to settings["pageSize"], "port" to endpoint["port"])
    }
}
```

### C#

#### `server/models/CatalogSettings.cs`

```cs
[Settings({"path":"catalog"})]
public sealed class CatalogSettings {
    [Min(1)]
    [Max(100)]
    public int pageSize = 20;
}
```

#### `server/models/Endpoint.cs`

```cs
public sealed class Endpoint {
    [Setting("${yon.server.port}")]
    public long port;
    [Setting("${yon.redis.url:redis://127.0.0.1:6379}")]
    public string redis = "";
}
```

#### `server/controllers/ConfigurationController.cs`

```cs
[RequestRoute("/configuration")]
[Public]
class ConfigurationController {
    [GetRoute]
    public object GetConfiguration() {
        var applicationJson = System.Environment.GetEnvironmentVariable("APPLICATION_JSON") ?? "{}";
        var members = BehaviorJSON.Parse(applicationJson);
        var application = BehaviorJSON.Object(new System.Collections.Generic.Dictionary<string, BehaviorJSON> { ["yon"] = members });
        var settings = Behaviors.properties(typeof(CatalogSettings), application);
        var endpoint = Behaviors.values(typeof(Endpoint), application);
        var pageSize = settings.Get("pageSize").Integer;
        var port = endpoint.Get("port").Integer;
        return new { pageSize, port };
    }
}
```

### Rust

#### `server/models/CatalogSettings.rs`

```rs
#[Settings({"path":"catalog","defaults":{"pageSize":20}})]
struct CatalogSettings {
    #[Min(1)]
    #[Max(100)]
    pageSize: i64,
}
```

#### `server/models/Endpoint.rs`

```rs
#[allow(dead_code)]
struct Endpoint {
    #[Setting("${yon.server.port}")]
    port: u16,
}
```

#### `server/controllers/ConfigurationController.rs`

```rs
#[RequestRoute("/configuration")]
#[Public]
struct ConfigurationController {}
impl ConfigurationController {
    fn new() -> Self { Self {} }
    #[allow(non_snake_case)]
    #[GetRoute]
    fn get_configuration(&self) -> Json {
        let application_json = std::env::var("APPLICATION_JSON").expect("supervisor configuration");
        let members: BehaviorValue = Json::parse(&application_json).expect("validated configuration").into();
        let application = BehaviorValue::object([("yon", members)]);
        let settings = Behaviors::properties::<CatalogSettings>(&application).expect("catalog settings");
        let endpoint = Behaviors::values::<Endpoint>(&application).expect("endpoint settings");
        let page_size = settings.get("pageSize").expect("page size").clone();
        let port = endpoint.get("port").expect("port").clone();
        let result = BehaviorValue::object([("pageSize", page_size), ("port", port)]);
        let result_json = result.to_json(1024).expect("bounded output");
        Json::parse(&result_json).expect("valid JSON")
    }
}
```

### Dart

#### `server/models/CatalogSettings.dart`

```dart
import 'dart:convert';
import 'dart:io';

@Settings({"path":"catalog"})
class CatalogSettings {
  @Min(1)
  @Max(100)
  int pageSize = 20;
}
```

#### `server/models/Endpoint.dart`

```dart
import 'dart:convert';
import 'dart:io';

class Endpoint {
  @Setting("${yon.server.port}")
  int port = 0;
  @Setting("${yon.redis.url:redis://127.0.0.1:6379}")
  String redis = '';
}
```

#### `server/controllers/ConfigurationController.dart`

```dart
import 'dart:convert';
import 'dart:io';

@RequestRoute("/configuration")
@Public
class ConfigurationController {
  @GetRoute
  Object? getConfiguration() {
    final applicationJson = Platform.environment['APPLICATION_JSON'] ?? '{}';
    final application = <String, Object?>{'yon': jsonDecode(applicationJson)};
    final settings = Behaviors.properties(CatalogSettings, application) as Map;
    final endpoint = Behaviors.values(Endpoint, application) as Map;
    return {'pageSize': settings['pageSize'], 'port': endpoint['port']};
  }
}
```

### Go

#### `server/models/CatalogSettings.go`

```go
// @Settings({"path":"catalog","defaults":{"pageSize":20}})
type CatalogSettings struct {
	// @Min(1)
	// @Max(100)
	pageSize int64
}
```

#### `server/models/Endpoint.go`

```go
type Endpoint struct {
	// @Setting("${yon.server.port}")
	port uint16
}
```

#### `server/controllers/ConfigurationController.go`

```go
import (
	"encoding/json"
	"os"
)

// @RequestRoute("/configuration")
// @Public
type ConfigurationController struct{}

// @GetRoute
func (controller *ConfigurationController) GetConfiguration() (any, error) {
	var members map[string]any
	err := json.Unmarshal([]byte(os.Getenv("APPLICATION_JSON")), &members)
	if err != nil {
		return nil, err
	}
	application := map[string]any{"yon": members}
	settings, err := BehaviorsProperties[CatalogSettings](application)
	if err != nil {
		return nil, err
	}
	endpoint, err := BehaviorsValues[Endpoint](application)
	if err != nil {
		return nil, err
	}
	pageSize := settings.(map[string]any)["pageSize"]
	port := endpoint.(map[string]any)["port"]
	return map[string]any{"pageSize": pageSize, "port": port}, nil
}
```

## A complete worked example

This example composes one Server unit from four one-class TypeScript files. It
combines `Settings`, `Setting`, `Setup`, `WhenProfile` and
`WhenSetting`. The profile name is itself a property, so the selected
file determines which Setup is active. The handler reads no environment
variable except the reserved snapshot. Select the production file with
`--profile production`.

### `server/application.json`

```json
{
  "server": {
    "host": "127.0.0.1",
    "port": 8080
  },
  "redis": {
    "url": "redis://127.0.0.1:6379"
  },
  "active": {
    "profile": "development"
  },
  "catalog": {
    "page": {
      "size": 20
    },
    "cache": {
      "enabled": false
    }
  }
}
```

### `server/application.production.json`

```json
{
  "server": {
    "port": 9000
  },
  "active": {
    "profile": "production"
  },
  "catalog": {
    "cache": {
      "enabled": true
    }
  }
}
```

### `server/models/CatalogProperties.ts`

```typescript
@Settings({"path":"catalog"})
export default class CatalogProperties {
  @Min(1)
  @Max(100)
  pageSize: integer = 20;
  cacheEnabled: boolean = false;
}
```

### `server/models/Endpoint.ts`

```typescript
export default class Endpoint {
  @Setting("${yon.server.port}")
  port!: number;
  @Setting("${yon.redis.url}")
  redis!: string;
  @Setting("${yon.active.profile:development}")
  profile!: string;
}
```

### `server/controllers/ProductsController.ts`

```typescript
@RequestRoute("/products")
@Public
class ProductsController {
  @GetRoute
  async getProducts() {
    const application = { yon: JSON.parse(String(process.env.APPLICATION_JSON)) };
    const catalog = Behaviors.properties(CatalogProperties, application);
    const endpoint = Behaviors.values(Endpoint, application);
    const lifetime = new AbortController();
    const context = await Behaviors.create(ProductionSetup, {
      partition: 'public-catalog', signal: lifetime.signal,
      profiles: [String(endpoint.profile)], properties: application,
    });
    context.dispose();
    lifetime.abort();
    return { pageSize: Number(catalog.pageSize), port: Number(endpoint.port) };
  }
}
```

### `server/setups/ProductionSetup.ts`

```typescript
@Setup
@WhenProfile('production')
@WhenSetting({"name":"catalog.cache.enabled","havingValue":"true","matchIfMissing":false})
class ProductionSetup {
  static configure() { return {}; }
}
```

The compiler discovers these same-language files in `server/models/` and
the role folders (ADR 0031, ADR 0041). `CatalogProperties` and `Endpoint` are
models: they carry binding annotations only, and neither becomes an
injectable provider. A plain class in a role folder such as
`server/delegates/` fails with `YC1363`. Unknown keys under `catalog` fail
the `Settings` binding. A public controller method only coordinates, so it
holds no `try` and no `??` (`YC1314`).

What happens:

- With the base file, `Behaviors.create` fails with `inactive-configuration`
  before `configure` runs. The reason: the profile is `development` and the
  cache is off.
- With `--profile production`, both conditions pass. `endpoint.port` is 9000.
  `catalog.pageSize` is still 20, from the base file.
- The handler reads nothing from the process environment except the reserved
  snapshot. Nothing in this example returns the snapshot itself.

## Deployment authority stays outside the file

Application files cannot select any of these:

- whether handlers inherit the environment
- native capabilities
- host security policy

These stay explicit deployment decisions. Application configuration gives no
authority. A project can ask for weaker handler isolation
(`handlers.isolation.mode`) or weaker egress enforcement
(`egress.enforcement`), but the operator's `yckr --k serve --isolation-floor`
and `--egress-floor` flags set the weakest it may have. The old `YON_ISOLATION`
variable has no effect.

In Firecracker mode:

- The supervised control program receives the private configuration
  environment value.
- The operator owns the integration. That integration must explicitly copy the
  value into the guest.
- KYCKR does not automatically forward the host environment into a microVM
  (a small virtual machine).
- The existing limits on languages and artifact transfer still apply.

See [ADR 0014](adr/0014-environment-selected-yon-isolation.md) and
[ADR 0023](adr/0023-private-application-configuration.md).

## Migration from v2

1. Move `application.json` from the project root into `server/`. Move every
   `application-<profile>.json` there too, and rename it to
   `application.<profile>.json`, with a dot.
2. Move a root `manifest.json` into `client/`.
   If a file stays at the root, the build stops and says where the file
   belongs.
3. Move the members of the `yon` section to the top level of
   `server/application.json`, and remove the `yon` key. Do this in each profile
   too.
4. Move the `tac` section of `application.json` into `client/manifest.json` as
   its `tac` member. If the project has no manifest, create one. `name` and
   `start_url` are enough to start.
5. `.env` stays in the project root. Its names no longer set properties. Write
   a placeholder in the JSON file for each secret, such as
   `"password": "${DATABASE_PASSWORD}"`, and use the same name in `.env`.
6. Change any client that loaded `/.tachyon/application.json` to load
   `/manifest.webmanifest`.

`yckr --kw migrate` reports each of these moves.

These do not change: paths such as `yon.server.port`, `TAC_`/`YON_` names in
annotations, `Setting` expressions and the snapshot that handlers receive.

See [ADR 0034](adr/0034-tac-configuration-is-the-web-app-manifest.md) and the
v3 schema (YCKR at rev e11ba235, folder `api/application-config/v3/`).

## Migration from v1

1. Move server/datasource/redis into the yon namespace.
2. Convert properties.TAC_*/YON_* to nested paths.
3. Move secrets into .env.
4. Write each secret property as a `${NAME}` placeholder that is the whole value.
5. Update Setting paths.
6. Pass the canonical snapshot to explicit property binding.

See [ADR 0026](adr/0026-json-results-and-separated-configuration.md) and the
v2 schema (YCKR at rev e11ba235, folder `api/application-config/v2/`). The v1 schema stays as a
historical record. YCKR does not silently accept the old way of writing
configuration.
