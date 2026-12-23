use crate::Failure;
use crate::KwyckrCode;
use std::path::Path;
use yckr_core::failure::{diagnostic, source_span};

pub(super) struct UnprovidedCapability {
    extension: &'static str,
    label: &'static str,
    name: &'static str,
    help: &'static str,
}

impl UnprovidedCapability {
    const CODE: u16 = 1407;
    const FILE_PICKER: &'static str = "FilePicker";
    const LOGIN_ITEM: &'static str = "LoginItem";
    const MODELS: &'static str = "client/models";
    const RUBY: &'static str = "rb";
    const LUA: &'static str = "lua";
    const RUBY_TYPE: &'static str = "# @return [";
    const RUBY_COMMENT: char = '#';
    const RUBY_FIELD: &'static str = "attr_";
    const LUA_TYPE: &'static str = "---@type ";
    const HELP: &'static str = "Open the file picker from a JavaScript, TypeScript, Rust, Swift, C# or Kotlin service (ADR 0089), and pass what it reads to this service.";
    const GO_HELP: &'static str = "Use the Files browser API in Go instead (ADR 0116): grant \"files\" in tac.browserApis, add a `// @Needs` field `files Files`, and call files.Pick.";
    const LOGIN_ITEM_HELP: &'static str = "Use the login item from a JavaScript, TypeScript, Rust, Swift, C# or Kotlin service (ADR 0154), and pass its status to this service.";
    const REFUSED: [Self; 10] = [
        Self::file_picker("java", "Java", Self::HELP),
        Self::file_picker("go", "Go", Self::GO_HELP),
        Self::login_item("dart", "Dart"),
        Self::login_item("rb", "Ruby"),
        Self::login_item("py", "Python"),
        Self::login_item("fs", "F#"),
        Self::login_item("hpp", "C++"),
        Self::login_item("java", "Java"),
        Self::login_item("go", "Go"),
        Self::login_item("lua", "Lua"),
    ];

    pub(super) fn refuse(snapshot_root: &Path, class: &str, path: &Path) -> Result<(), Failure> {
        let extension = path.extension().and_then(|extension| extension.to_str());
        Self::REFUSED
            .iter()
            .filter(|refused| Some(refused.extension) == extension)
            .try_for_each(|refused| refused.refuse_service(snapshot_root, class, path))
    }

    const fn file_picker(extension: &'static str, label: &'static str, help: &'static str) -> Self {
        Self {
            extension,
            label,
            name: Self::FILE_PICKER,
            help,
        }
    }

    const fn login_item(extension: &'static str, label: &'static str) -> Self {
        Self {
            extension,
            label,
            name: Self::LOGIN_ITEM,
            help: Self::LOGIN_ITEM_HELP,
        }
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
        let relative = path
            .strip_prefix(snapshot_root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        self.first_use(&source)
            .filter(|_| !self.is_application_model(snapshot_root))
            .map_or(Ok(()), |at| Err(self.failure(class, &relative, at)))
    }

    fn is_application_model(&self, snapshot_root: &Path) -> bool {
        crate::annotation_modules::Discovery::role_paths(snapshot_root, Path::new(Self::MODELS))
            .unwrap_or_default()
            .iter()
            .any(|path| path.file_stem().is_some_and(|stem| stem == self.name))
    }

    fn first_use(&self, source: &str) -> Option<usize> {
        match self.extension {
            Self::RUBY => self.ruby_field(source),
            Self::LUA => self.lua_field(source),
            _ => self.code_word(source),
        }
    }

    fn ruby_field(&self, source: &str) -> Option<usize> {
        let declared = format!("{}{}]", Self::RUBY_TYPE, self.name);
        source
            .match_indices(&declared)
            .find(|(at, text)| Self::documents_ruby_field(&source[at + text.len()..]))
            .map(|(at, _)| at + Self::RUBY_TYPE.len())
    }

    fn documents_ruby_field(rest: &str) -> bool {
        rest.lines()
            .skip(1)
            .map(str::trim)
            .find(|line| !line.starts_with(Self::RUBY_COMMENT))
            .is_some_and(|line| line.starts_with(Self::RUBY_FIELD))
    }

    fn lua_field(&self, source: &str) -> Option<usize> {
        let declared = format!("{}{}", Self::LUA_TYPE, self.name);
        source
            .match_indices(&declared)
            .find(|(at, text)| !Self::continues_name(source[at + text.len()..].chars().next()))
            .map(|(at, _)| at + Self::LUA_TYPE.len())
    }

    fn code_word(&self, source: &str) -> Option<usize> {
        let code = yckr_core::lexical::code_mask(self.extension, source).code;
        source
            .match_indices(self.name)
            .map(|(at, _)| at)
            .find(|at| self.is_code_word(source, &code, *at))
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
