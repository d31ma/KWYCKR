use super::WebLanguage;
use crate::Failure;
use crate::KwyckrCode;
use std::path::{Path, PathBuf};
use yckr_core::failure::{diagnostic, source_span};

pub(super) struct UnprovidedCapability {
    language: WebLanguage,
    extension: &'static str,
    label: &'static str,
    name: &'static str,
    help: &'static str,
}

impl UnprovidedCapability {
    const CODE: u16 = 1407;
    const FILE_PICKER: &'static str = "FilePicker";
    const LOGIN_ITEM: &'static str = "LoginItem";
    const HELP: &'static str = "Open the file picker from a JavaScript, TypeScript, Rust, Swift, C# or Kotlin service (ADR 0089), and pass what it reads to this service.";
    const GO_HELP: &'static str = "Use the Files browser API in Go instead (ADR 0116): grant \"files\" in tac.browserApis, add a `// @Needs` field `files Files`, and call files.Pick.";
    const LOGIN_ITEM_HELP: &'static str = "Use the login item from a JavaScript, TypeScript, Rust, Swift, C# or Kotlin service (ADR 0153), and pass its status to this service.";
    const REFUSED: [Self; 4] = [
        Self::java(Self::FILE_PICKER, Self::HELP),
        Self::java(Self::LOGIN_ITEM, Self::LOGIN_ITEM_HELP),
        Self::go(Self::FILE_PICKER, Self::GO_HELP),
        Self::go(Self::LOGIN_ITEM, Self::LOGIN_ITEM_HELP),
    ];

    pub(super) fn refuse(
        snapshot_root: &Path,
        language: WebLanguage,
        chosen: &[(String, String, PathBuf)],
    ) -> Result<(), Failure> {
        Self::REFUSED
            .iter()
            .filter(|refused| refused.language == language)
            .try_for_each(|refused| refused.refuse_services(snapshot_root, chosen))
    }

    const fn java(name: &'static str, help: &'static str) -> Self {
        Self {
            language: WebLanguage::Java,
            extension: "java",
            label: "Java",
            name,
            help,
        }
    }

    const fn go(name: &'static str, help: &'static str) -> Self {
        Self {
            language: WebLanguage::Go,
            extension: "go",
            label: "Go",
            name,
            help,
        }
    }

    fn refuse_services(
        &self,
        snapshot_root: &Path,
        chosen: &[(String, String, PathBuf)],
    ) -> Result<(), Failure> {
        chosen
            .iter()
            .try_for_each(|(_, class, path)| self.refuse_service(snapshot_root, class, path))
    }

    fn refuse_service(
        &self,
        snapshot_root: &Path,
        class: &str,
        path: &Path,
    ) -> Result<(), Failure> {
        let Ok(source) = std::fs::read_to_string(path) else {
            return Ok(());
        };
        let code = yckr_core::lexical::code_mask(self.extension, &source).code;
        let relative = path
            .strip_prefix(snapshot_root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        source
            .match_indices(self.name)
            .map(|(at, _)| at)
            .find(|at| self.is_code_word(&source, &code, *at))
            .map_or(Ok(()), |at| Err(self.failure(class, &relative, at)))
    }

    fn failure(&self, class: &str, relative: &str, at: usize) -> Failure {
        let Self { label, name, .. } = self;
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!(
                "{class} needs a {name}, but {label} services have no {name} provider, so the page could never fill that field."
            ),
            Some(String::from(self.help)),
            source_span(relative, at, at + name.len()),
        ))
    }

    fn is_code_word(&self, source: &str, code: &[bool], at: usize) -> bool {
        let before = source[..at].chars().next_back();
        let after = source[at + self.name.len()..].chars().next();
        [
            code.get(at).copied().unwrap_or(false),
            !Self::continues_name(before),
            !Self::continues_name(after),
        ] == [true; 3]
    }

    fn continues_name(character: Option<char>) -> bool {
        character.is_some_and(|character| {
            [character.is_alphanumeric(), character == '_'].contains(&true)
        })
    }
}
