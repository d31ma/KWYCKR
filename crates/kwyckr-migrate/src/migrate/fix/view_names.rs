use super::edits::TextEdit;
use super::scan::SourceText;
use html5gum::{DefaultEmitter, Token, Tokenizer};

pub(super) struct ViewNames<'a> {
    source: &'a str,
    fields: &'a [String],
    instance: &'a str,
}

struct ViewExpression<'a> {
    start: usize,
    text: &'a str,
    declares: &'a str,
}

impl<'a> ViewNames<'a> {
    const REFUSED_MARKUP: [&'static str; 4] = ["<script", "<style", "<!--", "{{"];
    const REFUSED_CODE: [&'static str; 5] = ["{", "=>", "...", "&quot;", "&#"];
    const LOOP: &'static str = ":for";
    const LOOP_WORD: &'static str = " of ";
    const EVENT: &'static str = "on:";

    pub(super) fn edits(
        source: &'a str,
        fields: &'a [String],
        instance: &'a str,
    ) -> Option<Vec<TextEdit>> {
        let view = Self {
            source,
            fields,
            instance,
        };
        let refused = Self::REFUSED_MARKUP
            .iter()
            .any(|markup| source.contains(markup));
        (!refused).then_some(())?;
        let mut expressions = view.attributes()?;
        expressions.extend(view.texts()?);
        let found: Option<Vec<Vec<(String, TextEdit)>>> = expressions
            .iter()
            .map(|expression| view.expression_edits(expression))
            .collect();
        let found: Vec<(String, TextEdit)> = found?.into_iter().flatten().collect();
        let every_field_is_read = fields
            .iter()
            .all(|field| found.iter().any(|(name, _)| name == field));
        every_field_is_read.then(|| found.into_iter().map(|(_, edit)| edit).collect())
    }

    fn attributes(&self) -> Option<Vec<ViewExpression<'a>>> {
        let emitter = DefaultEmitter::<usize>::new_with_span();
        let mut found = Vec::new();
        for token in Tokenizer::new_with_emitter(self.source, emitter).flatten() {
            let Token::StartTag(tag) = token else {
                continue;
            };
            for (name, value) in &tag.attributes {
                let name = String::from_utf8_lossy(name);
                let value_text = String::from_utf8_lossy(&value.value);
                found.push(self.attribute(&name, &value_text, value.span.start)?);
            }
        }
        Some(found.into_iter().flatten().collect())
    }

    fn attribute(
        &self,
        name: &str,
        value: &str,
        start: usize,
    ) -> Option<Option<ViewExpression<'a>>> {
        let dynamic = [name.starts_with(':'), name.starts_with(Self::EVENT)].contains(&true);
        let empty = value.is_empty();
        if [dynamic, empty] != [true, false] {
            return self.is_plain(name, value).then_some(None);
        }
        let written = self.source.get(start..)?;
        let opening = written
            .strip_prefix(name)?
            .strip_prefix("=\"")?
            .strip_prefix(value)?;
        opening.starts_with('"').then_some(())?;
        let from = start + name.len() + 2;
        let text = &self.source[from..from + value.len()];
        let declares = Self::declared(name, text);
        Some(Some(ViewExpression {
            start: from,
            text,
            declares,
        }))
    }

    fn is_plain(&self, name: &str, value: &str) -> bool {
        let reads = self.fields.iter().any(|field| value.contains(field));
        [
            value.contains('{'),
            [name.contains(':'), reads] == [true, true],
        ] == [false, false]
    }

    fn declared<'t>(name: &str, text: &'t str) -> &'t str {
        let is_loop = name == Self::LOOP;
        let head = text
            .split_once(Self::LOOP_WORD)
            .or_else(|| text.split_once('='))
            .map_or(text, |(head, _)| head);
        [&text[..0], head][usize::from(is_loop)]
    }

    fn texts(&self) -> Option<Vec<ViewExpression<'a>>> {
        let mut found = Vec::new();
        let mut inside_tag = false;
        let mut quote = None;
        let mut at = 0;
        while let Some(byte) = self.source.as_bytes().get(at) {
            match (inside_tag, quote, byte) {
                (true, Some(open), _) if open == byte => quote = None,
                (true, None, b'"' | b'\'') => quote = Some(byte),
                (true, None, b'>') => inside_tag = false,
                (false, _, b'<') => {
                    let next = self.source.as_bytes().get(at + 1)?;
                    [next.is_ascii_alphabetic(), *next == b'/']
                        .contains(&true)
                        .then_some(())?;
                    inside_tag = true;
                }
                (false, _, b'{') => {
                    let end = at + self.source[at..].find('}')?;
                    found.push(ViewExpression {
                        start: at + 1,
                        text: &self.source[at + 1..end],
                        declares: "",
                    });
                    at = end;
                }
                _ => {}
            }
            at += 1;
        }
        Some(found)
    }

    fn expression_edits(&self, expression: &ViewExpression<'_>) -> Option<Vec<(String, TextEdit)>> {
        let refused = Self::REFUSED_CODE
            .iter()
            .any(|code| expression.text.contains(code));
        (!refused).then_some(())?;
        let text = SourceText::read("js", expression.text)?;
        let taken = !text.code_words(self.instance).is_empty();
        let declared = SourceText::read("js", expression.declares)?;
        let hidden = self
            .fields
            .iter()
            .any(|field| !declared.code_words(field).is_empty());
        ([taken, hidden] == [false, false]).then_some(())?;
        let edits = self.fields.iter().flat_map(|field| {
            Self::uses(&text, field).into_iter().map(|at| {
                let edit = TextEdit::insert(expression.start + at, &format!("{}.", self.instance));
                (field.clone(), edit)
            })
        });
        Some(edits.collect())
    }

    fn uses(text: &SourceText<'_>, field: &str) -> Vec<usize> {
        text.code_words(field)
            .into_iter()
            .filter(|at| {
                let before = text.previous_code(*at).map(|before| text.bytes[before]);
                before != Some(b'.')
            })
            .collect()
    }
}
