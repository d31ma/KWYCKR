use std::collections::BTreeSet;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type CheckResult = Result<(), Box<dyn Error>>;

struct NeutralBuiltNames;

impl NeutralBuiltNames {
    const BUNDLE: &'static str = "bundle";
    const PUBLISHED: &'static str = "dist/web";
    const MANIFEST: &'static str = "client/manifest.json";
    const MANIFEST_TEXT: &'static str = r#"{"name":"Plain","start_url":"/","tac":{"application":{"id":"dev.example.plain","version":"1.0.0"}}}"#;
    const PAGE: &'static str = "client/pages/tac.html";
    const PAGE_TEXT: &'static str = "<plain-home />";
    const VIEW: &'static str = "client/components/plain/home/tac.html";
    const VIEW_TEXT: &'static str = "<main><h1>Home</h1></main>";
    const COMPRESSED: [&'static str; 2] = ["br", "gz"];
    const TOOL_NAME: &'static str = "kwyckr";
    const WEB_SOURCE_FOLDERS: [&'static str; 2] = ["runtimes", "crates/kwyckr/src"];
    const NATIVE_APP_FOLDER: &'static str = "crates/kwyckr/src/native";
    const RUST_EXTENSION: &'static str = "rs";
    const OLD_NAMES: [&'static str; 2] = ["tachyon", "tac-"];
    const OLD_NAMES_STILL_WRITTEN: [&'static str; 65] = [
        "--_tac-owner",
        "__tachyon",
        "__tachyon_create_owner__",
        "__tachyon_event_owners__",
        "__tachyon_event_plan__",
        "__tachyon_own_context__",
        "__tachyon_required_args__",
        "__tachyonapplicationstatenow",
        "__tachyonbrowserapibridge",
        "__tachyoncamerapresent",
        "__tachyoncompanionpublish",
        "__tachyoncompanionqueue",
        "__tachyondispose",
        "__tachyonhold",
        "__tachyonlisten",
        "__tachyonnativefilepicker",
        "__tachyonnativefilepickerroute",
        "__tachyonnativegrants",
        "__tachyonnativehostcall",
        "__tachyonneeds",
        "__tachyonnotificationpermission",
        "__tachyonrefresh",
        "__tachyonsend",
        "__tachyonstoredchanged",
        "__tachyonstream",
        "__tachyontac",
        "__tachyonwindowcontrols",
        "data-tac-scope",
        "data-tachyon-mount-error",
        "data-tachyon-runtime",
        "tac-client",
        "tac-shell",
        "tachyon",
        "tachyon-app-tables",
        "tachyon-browser-apis",
        "tachyon-cache",
        "tachyon-component",
        "tachyon-island",
        "tachyon-runtime",
        "tachyon-shell",
        "tachyon-static-",
        "tachyon-store",
        "tachyon-sw",
        "tachyon-view",
        "tachyon-yon-origin",
        "tachyon-yon-origins",
        "tachyon_hot",
        "tachyonactive",
        "tachyoncacheerror",
        "tachyoncomponent",
        "tachyonenvironment",
        "tachyoneventerror",
        "tachyonevents",
        "tachyonmount",
        "tachyonmounterror",
        "tachyonnativeerror",
        "tachyonrendered",
        "tachyonrendererror",
        "tachyonsignalerror",
        "x-tachyon-cache-bytes",
        "x-tachyon-cached-at",
        "x-tachyon-capability",
        "x-tachyon-capability-request",
        "x-tachyon-expires-at",
        "x-tachyon-used-at",
    ];

    fn write(root: &Path, relative: &str, contents: &str) -> CheckResult {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().ok_or("the fixture file has no folder")?)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    fn built_site(project: &Path) -> Result<PathBuf, Box<dyn Error>> {
        Self::write(project, Self::MANIFEST, Self::MANIFEST_TEXT)?;
        Self::write(project, Self::PAGE, Self::PAGE_TEXT)?;
        Self::write(project, Self::VIEW, Self::VIEW_TEXT)?;
        let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .arg(Self::BUNDLE)
            .arg(project)
            .output()?;
        assert!(
            output.status.success(),
            "the build failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(project.join(Self::PUBLISHED))
    }

    fn files(folder: &Path, found: &mut Vec<PathBuf>) -> CheckResult {
        for entry in std::fs::read_dir(folder)? {
            Self::add(entry?.path(), found)?;
        }
        Ok(())
    }

    fn add(path: PathBuf, found: &mut Vec<PathBuf>) -> CheckResult {
        if path.is_dir() {
            return Self::files(&path, found);
        }
        found.push(path);
        Ok(())
    }

    fn is_compressed(path: &Path) -> bool {
        path.extension()
            .is_some_and(|extension| Self::COMPRESSED.iter().any(|known| extension == *known))
    }

    fn is_word_character(character: char) -> bool {
        character.is_ascii_alphanumeric() || character == '_' || character == '-'
    }

    fn words_with(lower: &str, name: &str) -> Vec<String> {
        let mut words = Vec::new();
        for (start, _) in lower.match_indices(name) {
            words.push(Self::word_at(lower, start, name.len()));
        }
        words
    }

    fn word_at(lower: &str, start: usize, length: usize) -> String {
        let before = lower[..start]
            .rfind(|character| !Self::is_word_character(character))
            .map_or(0, |index| index + 1);
        let after = lower[start + length..]
            .find(|character| !Self::is_word_character(character))
            .map_or(lower.len(), |index| start + length + index);
        lower[before..after].to_owned()
    }

    fn text(site: &Path, path: &Path) -> Result<String, Box<dyn Error>> {
        let shown = path.strip_prefix(site)?.display().to_string();
        let contents = String::from_utf8_lossy(&std::fs::read(path)?).into_owned();
        Ok(format!("{shown}\n{contents}").to_ascii_lowercase())
    }

    fn names_tool(path: &Path) -> Result<bool, Box<dyn Error>> {
        let bytes = std::fs::read(path)?.to_ascii_lowercase();
        let name = Self::TOOL_NAME.as_bytes();
        Ok(bytes.windows(name.len()).any(|window| window == name))
    }

    fn workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
    }

    fn is_web_source(workspace: &Path, path: &Path) -> bool {
        let native = workspace.join(Self::NATIVE_APP_FOLDER);
        let rust = path
            .extension()
            .is_some_and(|extension| extension == Self::RUST_EXTENSION);
        !rust && !path.starts_with(native)
    }

    fn web_sources() -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let workspace = Self::workspace();
        let mut found = Vec::new();
        for folder in Self::WEB_SOURCE_FOLDERS {
            Self::files(&workspace.join(folder), &mut found)?;
        }
        found.retain(|path| Self::is_web_source(&workspace, path));
        Ok(found)
    }

    fn files_naming_tool(paths: &[PathBuf]) -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let mut naming = Vec::new();
        for path in paths {
            Self::add_when_naming(path, &mut naming)?;
        }
        Ok(naming)
    }

    fn add_when_naming(path: &Path, naming: &mut Vec<PathBuf>) -> CheckResult {
        if Self::names_tool(path)? {
            naming.push(path.to_path_buf());
        }
        Ok(())
    }

    fn findings(site: &Path, path: &Path, new_words: &mut BTreeSet<String>) -> CheckResult {
        let lower = Self::text(site, path)?;
        new_words.extend(Self::words_with(&lower, Self::TOOL_NAME));
        for name in Self::OLD_NAMES {
            let words = Self::words_with(&lower, name);
            new_words.extend(
                words
                    .into_iter()
                    .filter(|word| !Self::OLD_NAMES_STILL_WRITTEN.contains(&word.as_str())),
            );
        }
        Ok(())
    }
}

#[test]
fn a_built_site_names_no_tool() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let site = NeutralBuiltNames::built_site(workspace.path())?;
    let mut files = Vec::new();
    NeutralBuiltNames::files(&site, &mut files)?;
    assert!(!files.is_empty(), "the build wrote no files");
    let mut new_words = BTreeSet::new();
    for path in files
        .iter()
        .filter(|path| !NeutralBuiltNames::is_compressed(path))
    {
        NeutralBuiltNames::findings(&site, path, &mut new_words)?;
    }
    assert!(
        new_words.is_empty(),
        "built files name a tool: {new_words:?}"
    );
    let naming = NeutralBuiltNames::files_naming_tool(&files)?;
    assert!(
        naming.is_empty(),
        "built files hold the tool name as bytes: {naming:?}"
    );
    Ok(())
}

#[test]
fn web_runtime_sources_name_no_tool() -> CheckResult {
    let sources = NeutralBuiltNames::web_sources()?;
    assert!(!sources.is_empty(), "no web runtime sources were found");
    let naming = NeutralBuiltNames::files_naming_tool(&sources)?;
    assert!(
        naming.is_empty(),
        "sources compiled into web files hold the tool name: {naming:?}"
    );
    Ok(())
}
