use crate::Failure;
use crate::KwyckrCode;
use crate::template::{RequiredFields, ServiceDefinition, ServiceRegistry};
use std::ops::Range;
use std::path::Path;
use yckr_core::failure::{diagnostic, source_span};
use yckr_core::lower_first::lower_first;

pub(super) struct ScriptNeedNames<'a> {
    snapshot_root: &'a Path,
    services: &'a ServiceRegistry,
}

impl<'a> ScriptNeedNames<'a> {
    const CODE: u16 = 2015;
    const EXTENSIONS: [&'static str; 2] = ["js", "ts"];
    const BODY_START: char = '{';
    const MARKER: &'static str = "@Needs";
    const NAMED: &'static str = "@Named";
    const QUOTES: [char; 2] = ['"', '\''];
    const DECLARATION_ENDS: [char; 2] = [';', '}'];

    pub(super) const fn new(snapshot_root: &'a Path, services: &'a ServiceRegistry) -> Self {
        Self {
            snapshot_root,
            services,
        }
    }

    pub(super) fn refuse(&self, service: &ServiceDefinition) -> Result<(), Failure> {
        service
            .script_path()
            .filter(|path| Self::is_script(path))
            .map_or(Ok(()), |path| self.refuse_file(service.class(), path))
    }

    pub(super) fn refuse_delegates(&self) -> Result<(), Failure> {
        self.services
            .delegates()
            .iter()
            .try_for_each(|(class, path)| self.refuse_file(class, path))
    }

    fn is_script(path: &Path) -> bool {
        path.extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|extension| Self::EXTENSIONS.contains(&extension))
    }

    fn refuse_file(&self, class: &str, path: &Path) -> Result<(), Failure> {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|source| self.wrong_field(class, path, &source))
            .map_or(Ok(()), Err)
    }

    fn wrong_field(&self, class: &str, path: &Path, source: &str) -> Option<Failure> {
        let code = yckr_core::source_mask::masked_source(path, source).ok()?;
        let (class_name, body) = RequiredFields::class_body(&code, class)?;
        let start = class_name + code[class_name..].find(Self::BODY_START)? + 1;
        let place = start..start + body.len();
        let fields = crate::yon::required_fields(path, source, place).ok()?;
        body.match_indices(Self::MARKER)
            .filter_map(|(at, _)| Self::marked_field(body, at + Self::MARKER.len(), &fields))
            .find_map(|(marker, at, field)| {
                let meant = self.meant_by(&source[start + marker..start + at], field)?;
                Some(self.failure(path, (start + at, &field.0), meant))
            })
    }

    fn marked_field<'f>(
        body: &str,
        start: usize,
        fields: &'f [(String, String)],
    ) -> Option<(usize, usize, &'f (String, String))> {
        let declaration = Self::declaration(&body[start..])?;
        fields
            .iter()
            .filter_map(|field| Some((Self::word_position(declaration, &field.0)?, field)))
            .min_by_key(|(at, _)| *at)
            .map(|(at, field)| (start, start + at, field))
    }

    fn declaration(rest: &str) -> Option<&str> {
        let whole_marker = !rest.starts_with(Self::is_word_character);
        whole_marker
            .then(|| rest.split(Self::DECLARATION_ENDS).next())
            .flatten()
    }

    fn word_position(text: &str, word: &str) -> Option<usize> {
        text.match_indices(word)
            .map(|(at, _)| at)
            .find(|at| Self::is_word(text, *at..*at + word.len()))
    }

    fn is_word(text: &str, place: Range<usize>) -> bool {
        let before = text[..place.start].ends_with(Self::is_word_character);
        let after = text[place.end..].starts_with(Self::is_word_character);
        [before, after] == [false, false]
    }

    fn is_word_character(character: char) -> bool {
        character.is_alphanumeric() || ['_', '$'].contains(&character)
    }

    fn meant_by(&self, markers: &str, field: &(String, String)) -> Option<(&str, &str)> {
        let (name, field_type) = field;
        if self.services.get(name).is_some() {
            return None;
        }
        match markers.split_once(Self::NAMED) {
            Some((_, argument)) => self.named_service(argument),
            None => self.meant_service(name, field_type),
        }
    }

    fn named_service(&self, argument: &str) -> Option<(&str, &str)> {
        self.classes().find(|(_, class)| {
            Self::QUOTES
                .iter()
                .any(|quote| argument.contains(&format!("{quote}{class}{quote}")))
        })
    }

    fn classes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.services
            .iter()
            .map(|(instance, service)| (instance.as_str(), service.class()))
    }

    fn meant_service(&self, name: &str, field_type: &str) -> Option<(&str, &str)> {
        self.classes().find(|(_, class)| {
            [field_type, name].contains(&Self::wanted(class, field_type).as_str())
        })
    }

    fn wanted(class: &str, field_type: &str) -> String {
        if field_type.is_empty() {
            return lower_first(class);
        }
        class.to_owned()
    }

    fn failure(&self, path: &Path, field: (usize, &str), service: (&str, &str)) -> Failure {
        let (at, name) = field;
        let (instance, class) = service;
        let relative = path.strip_prefix(self.snapshot_root).unwrap_or(path);
        let portable = yckr_core::portable_path::PortablePath::of(relative);
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!(
                "The @Needs field '{name}' names no client service, so it would stay undefined. The page fills a Needs field by the name of the service: {class} is '{instance}'."
            ),
            Some(format!("Rename the field to '{instance}'.")),
            source_span(&portable, at, at + name.len()),
        ))
    }
}
