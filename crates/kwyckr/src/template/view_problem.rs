use super::nearest_name::NearestName;
use super::view_place::ViewPlace;
use crate::KwyckrCode;
use yckr_core::failure::{diagnostic, source_span};
use yckr_diagnostics::Diagnostic;

pub(super) struct ViewProblem {
    pub(super) path: String,
    pub(super) word: String,
    pub(super) message: String,
    pub(super) help: String,
}

impl ViewProblem {
    const CODE: u16 = 1311;
    const MOST_NAMES: usize = 12;

    pub(super) fn private_method(path: String, word: &str, class: &str, method: &str) -> Self {
        Self {
            message: format!("The view reads {path}, but {method} is a private method of {class}."),
            help: format!(
                "The page sees only the `pub` methods of a Rust service. Write `pub fn {method}` in {class}."
            ),
            word: word.to_owned(),
            path,
        }
    }

    pub(super) fn service_member(
        path: String,
        word: &str,
        class: &str,
        (extension, names, hints): (&str, &[String], &[String]),
    ) -> Self {
        let nearest = NearestName::find(word, hints);
        let rule = Self::service_rule(extension, nearest.unwrap_or_default());
        Self {
            message: format!(
                "The view reads {path}, but {word} is not a member of {class}{}",
                Self::question(nearest)
            ),
            help: format!(
                "{}{}",
                Self::help(&path, word, (class, &rule), nearest, names),
                Self::type_rule(nearest, names)
            ),
            word: word.to_owned(),
            path,
        }
    }

    pub(super) fn model_field(path: String, word: &str, model: &str, names: &[String]) -> Self {
        let nearest = NearestName::find(word, names);
        let rule = "A view writes a model field exactly as its JSON name.";
        Self {
            message: format!(
                "The view reads {path}, but {word} is not a field of the model {model}{}",
                Self::question(nearest)
            ),
            help: Self::help(&path, word, (model, rule), nearest, names),
            word: word.to_owned(),
            path,
        }
    }

    pub(super) fn unknown_name(name: &str) -> Self {
        Self {
            path: name.to_owned(),
            word: name.to_owned(),
            message: format!("The view uses {name}, but a view has no {name}."),
            help: String::from(
                "A view reads services, properties, loop names, data and page. Compute the value in a service, and show the field or call the method of that service.",
            ),
        }
    }

    pub(super) fn diagnostic(&self, place: &ViewPlace<'_>) -> Diagnostic {
        let range = place.word(&self.path, &self.word);
        let file = &place.program.source_path;
        let line = place.line(range.start);
        diagnostic(
            KwyckrCode::from_number(Self::CODE),
            format!("{file} line {line}: {}", self.message),
            Some(self.help.clone()),
            source_span(file, range.start, range.end),
        )
    }

    fn service_rule(extension: &str, nearest: &str) -> String {
        match extension {
            "go" => format!(
                "A Go service reaches the view with only the first letter of each exported name lowered: {} is {nearest}.",
                yckr_core::go_source::upper_first(nearest)
            ),
            "rs" => String::from(
                "A view writes a member of a service in camel case: `cpu_text` is cpuText.",
            ),
            _ => String::from("A view reads only the public members of a service."),
        }
    }

    fn type_rule(nearest: Option<&str>, names: &[String]) -> &'static str {
        match (nearest, names) {
            (None, [_, ..]) => {
                " A member reaches the view only when its type is text, a number, true or false, a model, or a list of these."
            }
            _ => "",
        }
    }

    fn question(nearest: Option<&str>) -> String {
        nearest.map_or_else(
            || String::from("."),
            |nearest| format!("; did you mean {nearest}?"),
        )
    }

    fn help(
        path: &str,
        word: &str,
        (owner, rule): (&str, &str),
        nearest: Option<&str>,
        names: &[String],
    ) -> String {
        let start = path.strip_suffix(word).unwrap_or(path);
        nearest.map_or_else(
            || Self::choices(word, owner, names),
            |nearest| format!("{rule} Write {start}{nearest}."),
        )
    }

    fn choices(word: &str, owner: &str, names: &[String]) -> String {
        if names.is_empty() {
            return format!("Correct the name, or add {word} to {owner}.");
        }
        let shown: Vec<&str> = names
            .iter()
            .take(Self::MOST_NAMES)
            .map(String::as_str)
            .collect();
        format!(
            "{owner} has {}. Correct the name, or add {word} to {owner}.",
            shown.join(", ")
        )
    }
}
