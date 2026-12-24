use super::script_need_field::ScriptNeedField;
use crate::template::RequiredFields;
use std::ops::Range;
use std::path::Path;

pub(super) struct ScriptNeedFields;

impl ScriptNeedFields {
    const EXTENSIONS: [&'static str; 2] = ["js", "ts"];
    const BODY_START: char = '{';
    const MARKER: &'static str = "@Needs";
    const DECLARATION_ENDS: [char; 2] = [';', '}'];

    pub(super) fn is_script(path: &Path) -> bool {
        path.extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|extension| Self::EXTENSIONS.contains(&extension))
    }

    pub(super) fn read(class: &str, path: &Path) -> Vec<ScriptNeedField> {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|source| Self::marked_fields(class, path, &source))
            .unwrap_or_default()
    }

    fn marked_fields(class: &str, path: &Path, source: &str) -> Option<Vec<ScriptNeedField>> {
        let code = yckr_core::source_mask::masked_source(path, source).ok()?;
        let (class_name, body) = RequiredFields::class_body(&code, class)?;
        let start = class_name + code[class_name..].find(Self::BODY_START)? + 1;
        let place = start..start + body.len();
        let fields = crate::yon::required_fields(path, source, place.clone()).ok()?;
        let marked = body
            .match_indices(Self::MARKER)
            .filter_map(|(at, _)| Self::marked_field(body, at + Self::MARKER.len(), &fields))
            .map(|(marker, at, field)| ScriptNeedField {
                name: field.0.clone(),
                type_name: field.1.clone(),
                markers: source[place.clone()][marker..at].to_owned(),
                start: start + at,
            })
            .collect();
        Some(marked)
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

    pub(super) fn is_word_character(character: char) -> bool {
        character.is_alphanumeric() || ['_', '$'].contains(&character)
    }
}
