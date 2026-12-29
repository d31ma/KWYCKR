use super::{AppName, AppTarget, ProjectChoices, TacLanguage};

pub(crate) struct BaseFiles;

impl BaseFiles {
    const GITIGNORE: &'static str = "node_modules\ndist\n.env\n.DS_Store\n.tachyon/\n";
    const TYPESCRIPT: &'static str = "7.0.2";
    const SHELL_ADVICE: &'static str = "The JavaScript ShellService receives `DocumentTitle` by injection and its test supplies a `Fake`. ";
    const FIELDS_FILLED_LATER: &'static str = "    \"strictPropertyInitialization\": false,\n";

    pub(crate) fn for_choices(app_name: &str, choices: &ProjectChoices) -> Vec<(String, String)> {
        vec![
            (String::from(".gitignore"), String::from(Self::GITIGNORE)),
            (
                String::from("app-env.d.ts"),
                String::from(include_str!("../../../../types/app-env.d.ts")),
            ),
            (
                String::from("app-behaviors.d.ts"),
                String::from(include_str!("../../../../types/app-behaviors.d.ts")),
            ),
            (String::from("README.md"), Self::readme(app_name, choices)),
            (
                String::from("package.json"),
                Self::package_json(app_name, choices),
            ),
        ]
    }

    pub(crate) fn jsconfig(realm: &str, typescript_only: bool) -> String {
        let fields = Self::field_check(typescript_only);
        format!(
            "{{\n  \"compilerOptions\": {{\n    \"strict\": true,\n{fields}    \"allowJs\": true,\n    \"checkJs\": true,\n    \"experimentalDecorators\": true,\n    \"target\": \"ESNext\",\n    \"module\": \"NodeNext\",\n    \"moduleResolution\": \"NodeNext\",\n    \"allowImportingTsExtensions\": true,\n    \"noEmit\": true,\n    \"paths\": {{\n      \"/*\": [\"./*\"]\n    }},\n    \"types\": []\n  }},\n  \"include\": [\n    \"../app-env.d.ts\",\n    \"../.tachyon/types/{realm}\",\n    \"**/*.js\",\n    \"**/*.ts\"\n  ]\n}}\n"
        )
    }

    fn field_check(typescript_only: bool) -> &'static str {
        if typescript_only {
            return "";
        }
        Self::FIELDS_FILLED_LATER
    }

    fn shell_advice(choices: &ProjectChoices) -> &'static str {
        if choices.tac.contains(&TacLanguage::JavaScript) {
            return Self::SHELL_ADVICE;
        }
        ""
    }

    fn package_json(app_name: &str, choices: &ProjectChoices) -> String {
        let package_name = AppName::package(app_name);
        let target_scripts: String = choices
            .native_targets()
            .into_iter()
            .map(AppTarget::bundle_script)
            .collect();
        let development = Self::development_dependencies(choices);
        format!(
            "{{\n  \"name\": \"{package_name}\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": {{\n{target_scripts}    \"serve\": \"yckr --kw serve\",\n    \"bundle\": \"yckr --kw bundle\",\n    \"preview\": \"yckr --kw preview --watch\",\n    \"test\": \"yckr --kw test --coverage\"\n  }}{development}\n}}\n"
        )
    }

    fn development_dependencies(choices: &ProjectChoices) -> String {
        if !choices.tac.contains(&TacLanguage::TypeScript) {
            return String::new();
        }
        format!(
            ",\n  \"devDependencies\": {{\n    \"typescript\": \"{}\"\n  }}",
            Self::TYPESCRIPT
        )
    }

    fn readme(app_name: &str, choices: &ProjectChoices) -> String {
        let shell = Self::shell_advice(choices);
        format!(
            "# {app_name}\n\n\
             ## Install the CLI\n\n\
             Install the `yckr` launcher and put it on your `PATH`. `yckr --kw` runs KWYCKR, the frontend, and `yckr --k` runs KYCKR, the backend.\n\n\
             ## Commands\n\n\
             | Command | What it does |\n|---|---|\n\
             | `yckr --kw bundle` | Builds the web app into `dist/web`. |\n\
             | `yckr --kw bundle --target ios` | Builds one native app (`macos`, `windows`, `linux`, `ios` or `android`) into `dist/`. |\n\
             | `yckr --kw preview` | Previews the built bundle. |\n\
             | `yckr --kw serve` | Runs the development or production server. |\n\
             | `yckr --kw test --coverage` | Runs every test unit and checks that each public method has a test. |\n\
             | `yckr --kw add language client ts` | Adds a language, a target (`yckr --kw add target ios`) or an example (`yckr --kw add feature sockets`). |\n\n\
             `yckr --kw serve` finds out whether the app has `client/`, `server/`, or both, and serves the frontend, the backend, or both.\n\n\
             ## Application configuration\n\n\
             - `client/manifest.json` is the web app manifest. Its `tac` member is the client's public configuration, and everything in it is sent to the browser.\n\
             - `client/shared/styles/app.css` is declared as foundation CSS in `tac.styleSources`. Keep document colours, fonts and resets there; put component layout and selectors in the component's own `view.css` beside `view.html`. Pages compose components and do not have CSS.\n\
             - Put startup behavior in a registered Service's `OnStart` method. {shell}Shared scripts do not run application startup.\n\
             - Stateless shared utilities belong in `client/shared/utils/TopicUtils.<ext>`, one matching class with static methods. Registered Services own state and lifecycle behavior.\n\
             - `server/application.json` belongs to the server only. Its members are the server's configuration without secrets, read as `yon.*` paths.\n\
             - The server's host and port come from the CLI arguments first, then from `server/application.<name>.json` (chosen with `yckr --k serve --profile <name>`), then from `server/application.json`.\n\
             - Datasource and Redis settings configure adapters that the application owns. They do not open connections by themselves.\n\
             - Put secrets only in `.env` at the project root, for example `DATABASE_PASSWORD=...`. A setting in `server/application.json` reads a secret by its name, for example `\"password\": \"${{DATABASE_PASSWORD}}\"` in `datasource`. Never commit credentials.\n\
             - Server handlers can read their private `APPLICATION_JSON` snapshot.\n\
             - Only `client/manifest.json` reaches client builds, and builds never open `.env`. Settings from the parent environment cannot override application values.\n\
             - Restart the server after you change its configuration or secrets.\n"
        )
    }
}
