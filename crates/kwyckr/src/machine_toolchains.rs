use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MachineToolchains {
    kotlin_wasm_stdlib: Option<PathBuf>,
    swift_wasm_sdk: Option<PathBuf>,
    swift_wasm_compiler: Option<PathBuf>,
    cpp_wasm_compiler: Option<PathBuf>,
    teavm_home: Option<PathBuf>,
    webview2_sdk: Option<PathBuf>,
    makemsix: Option<PathBuf>,
    javascript_runtime: Option<PathBuf>,
    #[serde(skip)]
    folder: PathBuf,
}

impl MachineToolchains {
    pub const FILE: &'static str = "application.local.json";
    const SECTION: &'static str = "toolchains";

    pub fn current() -> Result<&'static Self, String> {
        Self::loaded()
            .get_or_init(Self::load)
            .as_ref()
            .map_err(String::clone)
    }

    pub fn read(start: &Path) -> Result<Self, String> {
        let file = Self::nearest(start);
        Self::read_file(file)
    }

    pub fn read_within(start: &Path, root: &Path) -> Result<Self, String> {
        let file = Self::nearest_within(start, root);
        Self::read_file(file)
    }

    #[must_use]
    pub fn kotlin_wasm_stdlib(&self) -> Option<PathBuf> {
        self.resolved(self.kotlin_wasm_stdlib.as_deref())
    }

    #[must_use]
    pub fn swift_wasm_sdk(&self) -> Option<PathBuf> {
        self.resolved(self.swift_wasm_sdk.as_deref())
    }

    #[must_use]
    pub fn swift_wasm_compiler(&self) -> Option<PathBuf> {
        self.resolved(self.swift_wasm_compiler.as_deref())
    }

    #[must_use]
    pub fn cpp_wasm_compiler(&self) -> Option<PathBuf> {
        self.resolved(self.cpp_wasm_compiler.as_deref())
    }

    #[must_use]
    pub fn teavm_home(&self) -> Option<PathBuf> {
        self.resolved(self.teavm_home.as_deref())
    }

    #[must_use]
    pub fn webview2_sdk(&self) -> Option<PathBuf> {
        self.resolved(self.webview2_sdk.as_deref())
    }

    #[must_use]
    pub fn makemsix(&self) -> Option<PathBuf> {
        self.resolved(self.makemsix.as_deref())
    }

    #[must_use]
    pub fn javascript_runtime(&self) -> Option<PathBuf> {
        self.resolved(self.javascript_runtime.as_deref())
    }

    fn loaded() -> &'static OnceLock<Result<Self, String>> {
        static LOADED: OnceLock<Result<MachineToolchains, String>> = OnceLock::new();
        &LOADED
    }

    fn load() -> Result<Self, String> {
        let start = std::env::current_dir().unwrap_or_default();
        Self::read(&start)
    }

    fn nearest(start: &Path) -> Option<PathBuf> {
        start
            .ancestors()
            .map(|folder| folder.join(Self::FILE))
            .find(|file| file.is_file())
    }

    fn nearest_within(start: &Path, root: &Path) -> Option<PathBuf> {
        start
            .ancestors()
            .take_while(|folder| folder.starts_with(root))
            .map(|folder| folder.join(Self::FILE))
            .find(|file| file.is_file())
    }

    fn read_file(file: Option<PathBuf>) -> Result<Self, String> {
        match file {
            Some(file) => Self::parse(&file),
            None => Ok(Self::default()),
        }
    }

    fn parse(file: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(file).map_err(|error| Self::problem(file, &error))?;
        let value: Value =
            serde_json::from_str(&text).map_err(|error| Self::problem(file, &error))?;
        let section = value
            .get(Self::SECTION)
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        let mut toolchains: Self =
            serde_json::from_value(section).map_err(|error| Self::problem(file, &error))?;
        toolchains.folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
        Ok(toolchains)
    }

    fn problem(file: &Path, error: &dyn std::fmt::Display) -> String {
        format!(
            "{} cannot be read: {error}. Fix its \"toolchains\" object.",
            file.display()
        )
    }

    fn resolved(&self, path: Option<&Path>) -> Option<PathBuf> {
        path.map(|path| self.folder.join(path))
    }
}
