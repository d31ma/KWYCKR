# KWYCKR

KWYCKR is a frontend build tool. You write pages in standard HTML and put the
behavior in small service classes. KWYCKR builds a web app from them, and it
can package the same app for macOS, iOS, Android, Linux and Windows.

- **Files are routes.** `client/pages/view.html` is the home page.
  `client/pages/about/view.html` is `/about`.
- **HTML is the only view language.** Templates have expressions, conditions,
  loops, components and slots.
- **14 languages for services.** JavaScript, TypeScript, Dart, Rust, C#, F#,
  Go, Swift, Kotlin, Java, Ruby, Lua, Python and C++.
- **The browser renders the pages.** There is no server-side rendering.
- **The same input gives the same output.** Builds are deterministic.

KWYCKR is written in Rust. The program is one binary, `kwyckr`.

> [!IMPORTANT]
> **State: in development.** There is no release of `kwyckr` yet, so you build
> it from source. No platform is marked as supported yet. The files on the
> [releases page](https://github.com/d31ma/KWYCKR/releases) are older versions
> from before the project was renamed. Commands and file formats can still
> change.

## A short example

A page places components. This is `client/pages/view.html`:

```html
<catalog-grid />
```

A component holds the markup. This is `client/components/catalog/grid/view.html`:

```html
<main>
  <h1>Catalog</h1>
  <ul>
    <loop :for="product of catalog.products"><li>{product.name}</li></loop>
  </ul>
</main>
```

A service holds the data and the behavior. This is
`client/services/CatalogService.js`:

```javascript
@Service
export default class CatalogService {
  products = [{ name: 'Anvil' }, { name: 'Bellows' }]
}
```

The view reads the service by its short name: `CatalogService` is `catalog`.

## Build it

You need Git and [rustup](https://rustup.rs/). `rust-toolchain.toml` selects
the right Rust version, 1.97.1.

```sh
git clone --branch develop https://github.com/d31ma/KWYCKR.git
cd KWYCKR
cargo build --release --locked -p kwyckr-cli --bin kwyckr
```

The binary is `target/release/kwyckr`. On Windows it is
`target\release\kwyckr.exe`.

## Run it

Make a client-only app, then start the development server:

@@RUN@@

## Test it

@@TEST@@

## Platforms

| Target | How the app runs | State |
| --- | --- | --- |
| Web | In the browser | Tested in Chromium; some checks also in Firefox and WebKit |
| macOS | WKWebView | Tested on macOS |
| iOS | WKWebView | Tested in the simulator |
| Android | Android WebView | Tested in the emulator |
| Linux | WebKitGTK | Tested in a desktop session |
| Windows | WebView2 | Tested in a desktop session |

These tests ran on development builds. No target is "supported" yet.
[docs/SUPPORT_TIERS.md](docs/SUPPORT_TIERS.md) has the evidence for each target
and says what is still missing.

## Related projects

- [KYCKR](https://github.com/d31ma/KYCKR) is the backend. It runs the server
  part of an app.
- [YCKR](https://github.com/d31ma/YCKR) holds the shared code and the launcher,
  `yckr`. With the launcher, `yckr --kw` runs KWYCKR and `yckr --k` runs KYCKR.

## Documentation

- [Guide](docs/GUIDE.md): views, services, targets, all commands,
  configuration, security and migration.
- [Configuration](docs/APPLICATION_CONFIGURATION.md): every setting of an app.
- [Architecture](docs/architecture/OVERVIEW.md): how the parts work together.
- [Decision records](docs/adr/): why the project works the way it does.
- [Project plan](docs/PROJECT_PLAN.md) and
  [release gates](docs/CUTOVER.md): what is done and what is not.
- [All documents](docs/README.md).

Some documents and commands still use older names of the project.

## Contributing

Bug reports and changes are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md)
first. Everyone who takes part follows the
[Code of Conduct](CODE_OF_CONDUCT.md).

To report a security problem, follow [SECURITY.md](SECURITY.md). Do not open a
public issue for it.

## License

KWYCKR uses the [MIT License](LICENSE). [NOTICE](NOTICE) lists the licenses of
the third-party code in it.
