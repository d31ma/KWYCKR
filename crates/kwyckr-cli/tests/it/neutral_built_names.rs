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
    const PAGE: &'static str = "client/pages/view.html";
    const PAGE_TEXT: &'static str = "<plain-home />";
    const VIEW: &'static str = "client/components/plain/home/view.html";
    const VIEW_TEXT: &'static str = "<main><h1>Home</h1></main>";
    const COMPRESSED: [&'static str; 2] = ["br", "gz"];
    const TOOL_NAME: &'static str = "kwyckr";
    const WEB_SOURCE_FOLDERS: [&'static str; 2] = ["runtimes", "crates/kwyckr/src"];
    const NATIVE_APP_FOLDER: &'static str = "crates/kwyckr/src/native";
    const RUST_EXTENSION: &'static str = "rs";
    const OLD_LAYER_WORDS: [&'static str; 4] = ["Tac", "TAC", "Yon", "YON"];
    const CLASS_DECLARATION: &'static str = "class ";
    const NO_JAVASCRIPT: &'static str =
        "<noscript><h1>Home</h1><p>This page needs JavaScript.</p></noscript>";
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

    const TYPE_FILES: [&'static str; 2] = ["app-behaviors.d.ts", "app-env.d.ts"];
    const OLD_TOOL_NAMES: [&'static str; 3] = ["tachyon", "fylo", "dyckr"];
    const OLD_TYPE_NAMES: [&'static str; 6] = [
        "fylodocument",
        "tachyoncaptureresult",
        "tachyoncapturewindow",
        "tachyoncontentsurfacestate",
        "tachyonshortcut",
        "tachyonshortcutlistresult",
    ];
    const OLD_MEMBER_NAMES: [&'static str; 3] = [
        "__tachyonnativehostcall",
        "__tachyonnativeui",
        "tachyoncomponent",
    ];
    const HIDDEN_FOLDER: &'static str = ".tachyon/";
    const NEW_APP: &'static str = "plain";
    const DEPRECATED: &'static str = "@deprecated Use `";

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

    fn source_files() -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let workspace = Self::workspace();
        let mut found = Vec::new();
        for folder in Self::WEB_SOURCE_FOLDERS {
            Self::files(&workspace.join(folder), &mut found)?;
        }
        Ok(found)
    }

    fn web_sources() -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let workspace = Self::workspace();
        let mut found = Self::source_files()?;
        found.retain(|path| Self::is_web_source(&workspace, path));
        Ok(found)
    }

    fn written_sources() -> Result<Vec<PathBuf>, Box<dyn Error>> {
        let mut found = Self::source_files()?;
        found.retain(|path| {
            path.extension()
                .is_none_or(|extension| extension != Self::RUST_EXTENSION)
        });
        Ok(found)
    }

    fn continues_word(character: char) -> bool {
        character.is_ascii_alphanumeric() || character == '_'
    }

    fn is_code_name(before: &str, after: &str) -> bool {
        let mut following = after.chars();
        let member = following.next() == Some('.')
            && following
                .next()
                .is_some_and(|character| character.is_ascii_uppercase());
        member || before.ends_with(Self::CLASS_DECLARATION)
    }

    fn is_old_layer_text(line: &str, start: usize, word: &str) -> bool {
        let before = &line[..start];
        let after = &line[start + word.len()..];
        let whole =
            !before.ends_with(Self::continues_word) && !after.starts_with(Self::continues_word);
        whole && !Self::is_code_name(before, after)
    }

    fn holds_old_layer_word(line: &str) -> bool {
        Self::OLD_LAYER_WORDS.iter().any(|word| {
            line.match_indices(word)
                .any(|(start, _)| Self::is_old_layer_text(line, start, word))
        })
    }

    fn old_layer_lines(paths: &[PathBuf]) -> Result<Vec<String>, Box<dyn Error>> {
        let mut lines = Vec::new();
        for path in paths {
            let text = String::from_utf8_lossy(&std::fs::read(path)?).into_owned();
            let found = text.lines().filter(|line| Self::holds_old_layer_word(line));
            lines.extend(found.map(|line| format!("{}: {line}", path.display())));
        }
        Ok(lines)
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

    fn type_file(name: &str) -> Result<String, Box<dyn Error>> {
        Ok(std::fs::read_to_string(
            Self::workspace().join("types").join(name),
        )?)
    }

    fn old_tool_words(text: &str) -> Vec<String> {
        let lower = text.replace(Self::HIDDEN_FOLDER, "").to_ascii_lowercase();
        Self::OLD_TOOL_NAMES
            .iter()
            .flat_map(|name| Self::words_with(&lower, name))
            .filter(|word| !Self::OLD_MEMBER_NAMES.contains(&word.as_str()))
            .collect()
    }

    fn unknown_old_tool_words(text: &str) -> BTreeSet<String> {
        Self::old_tool_words(text)
            .into_iter()
            .filter(|word| !Self::OLD_TYPE_NAMES.contains(&word.as_str()))
            .collect()
    }

    fn new_app(folder: &Path) -> Result<PathBuf, Box<dyn Error>> {
        let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .args(["init", Self::NEW_APP])
            .current_dir(folder)
            .output()?;
        assert!(
            output.status.success(),
            "init failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(folder.join(Self::NEW_APP))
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

#[test]
fn a_built_page_asks_for_javascript_without_an_old_layer_word() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let site = NeutralBuiltNames::built_site(workspace.path())?;
    let page = std::fs::read_to_string(site.join("index.html"))?;
    assert!(page.contains(NeutralBuiltNames::NO_JAVASCRIPT), "{page}");
    let mut files = Vec::new();
    NeutralBuiltNames::files(&site, &mut files)?;
    files.retain(|path| !NeutralBuiltNames::is_compressed(path));
    let lines = NeutralBuiltNames::old_layer_lines(&files)?;
    assert!(
        lines.is_empty(),
        "built files hold an old layer word: {lines:#?}"
    );
    Ok(())
}

#[test]
fn runtime_messages_hold_no_old_layer_word() -> CheckResult {
    let sources = NeutralBuiltNames::written_sources()?;
    assert!(!sources.is_empty(), "no runtime sources were found");
    let lines = NeutralBuiltNames::old_layer_lines(&sources)?;
    assert!(
        lines.is_empty(),
        "runtime sources hold an old layer word: {lines:#?}"
    );
    Ok(())
}

#[test]
fn an_old_layer_word_is_found_in_text_but_not_in_a_code_name() {
    assert!(NeutralBuiltNames::holds_old_layer_word(
        "Tac requires JavaScript."
    ));
    assert!(NeutralBuiltNames::holds_old_layer_word(
        "No answer from Yon."
    ));
    assert!(!NeutralBuiltNames::holds_old_layer_word(
        "Tac.Invoke(request)"
    ));
    assert!(!NeutralBuiltNames::holds_old_layer_word(
        "public partial class Tac"
    ));
    assert!(!NeutralBuiltNames::holds_old_layer_word(
        "YON_APPLICATION_JSON and TacStore"
    ));
}

#[test]
fn shipped_type_files_use_no_old_tool_name() -> CheckResult {
    let mut words = BTreeSet::new();
    for name in NeutralBuiltNames::TYPE_FILES {
        words.extend(NeutralBuiltNames::unknown_old_tool_words(
            &NeutralBuiltNames::type_file(name)?,
        ));
    }
    assert!(
        words.is_empty(),
        "shipped type files hold an old tool name: {words:?}"
    );
    Ok(())
}

#[test]
fn an_old_type_name_only_points_at_its_new_name() -> CheckResult {
    let types = NeutralBuiltNames::type_file("app-env.d.ts")?;
    let mut declared = Vec::new();
    let lines: Vec<&str> = types.lines().collect();
    for pair in lines.windows(2) {
        let words = NeutralBuiltNames::old_tool_words(pair[1]);
        if words.is_empty() {
            continue;
        }
        assert!(
            pair[0].contains(NeutralBuiltNames::DEPRECATED),
            "an old type name is still used: {}",
            pair[1]
        );
        declared.extend(words);
    }
    declared.sort();
    assert_eq!(declared, NeutralBuiltNames::OLD_TYPE_NAMES);
    Ok(())
}

#[test]
fn a_new_app_holds_no_old_tool_name() -> CheckResult {
    let workspace = tempfile::tempdir()?;
    let app = NeutralBuiltNames::new_app(workspace.path())?;
    let mut files = Vec::new();
    NeutralBuiltNames::files(&app, &mut files)?;
    assert!(!files.is_empty(), "init wrote no files");
    let mut words = BTreeSet::new();
    for path in &files {
        words.extend(NeutralBuiltNames::unknown_old_tool_words(
            &NeutralBuiltNames::text(&app, path)?,
        ));
    }
    assert!(
        words.is_empty(),
        "a new app holds an old tool name: {words:?}"
    );
    Ok(())
}
