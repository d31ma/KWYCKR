use super::fixed_piece::FixedPiece;
use super::{AttributeValue, TemplateAttribute};
use std::collections::BTreeMap;
use yckr_core::html_escape::escape;

pub(super) struct FixedElement<'a> {
    tag: &'a str,
    attributes: &'a BTreeMap<String, TemplateAttribute>,
}

impl<'a> FixedElement<'a> {
    const PREFORMATTED: &'static str = "pre";
    const LINK: &'static str = "a";
    const LINK_TARGET: &'static str = "href";
    const PLAIN_BLOCK: &'static str = "div";
    const SENTENCE_TAGS: [&'static str; 8] = ["a", "h1", "h2", "h3", "h4", "h5", "h6", "p"];
    const KEPT_TAGS: [&'static str; 23] = [
        "blockquote",
        "caption",
        "dd",
        "dl",
        "dt",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "li",
        "ol",
        "p",
        "pre",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "tr",
        "ul",
    ];
    const INLINE_TAGS: [&'static str; 31] = [
        "a", "abbr", "b", "bdi", "bdo", "button", "cite", "code", "data", "del", "dfn", "em", "i",
        "ins", "kbd", "label", "mark", "output", "picture", "q", "ruby", "s", "samp", "small",
        "span", "strong", "sub", "sup", "time", "u", "var",
    ];

    pub(super) const fn new(
        tag: &'a str,
        attributes: &'a BTreeMap<String, TemplateAttribute>,
    ) -> Self {
        Self { tag, attributes }
    }

    pub(super) fn whole_page(pieces: Vec<FixedPiece>) -> String {
        let attributes = BTreeMap::new();
        FixedElement::new(Self::PLAIN_BLOCK, &attributes)
            .pieces(pieces)
            .iter()
            .map(FixedPiece::html)
            .collect()
    }

    pub(super) fn pieces(&self, mut children: Vec<FixedPiece>) -> Vec<FixedPiece> {
        let sentence = self.is_sentence(&children);
        let open = children.iter().any(FixedPiece::is_open);
        let whole = !(sentence && open);
        children.retain(|piece| piece.is_block() || (whole && !piece.is_open()));
        let holds_block = children.iter().any(FixedPiece::is_block);
        let body = Self::body(&children, sentence);
        let written = self.written(self.edged(&body), holds_block);
        self.placed(written, holds_block, open)
    }

    fn is_sentence(&self, children: &[FixedPiece]) -> bool {
        Self::SENTENCE_TAGS.contains(&self.tag) || children.iter().any(FixedPiece::is_direct_text)
    }

    fn body(children: &[FixedPiece], sentence: bool) -> String {
        let parts: Vec<&str> = children.iter().map(FixedPiece::html).collect();
        if sentence {
            return parts.concat();
        }
        let filled: Vec<&str> = parts
            .into_iter()
            .filter(|part| !part.trim().is_empty())
            .collect();
        filled.join(" ")
    }

    fn edged<'b>(&self, body: &'b str) -> &'b str {
        if self.is_inline() || self.tag == Self::PREFORMATTED {
            return body;
        }
        body.trim_matches(|letter: char| letter.is_ascii_whitespace())
    }

    fn placed(&self, written: Option<String>, holds_block: bool, open: bool) -> Vec<FixedPiece> {
        if holds_block || !self.is_inline() {
            return written.map(FixedPiece::Block).into_iter().collect();
        }
        let gap = open.then_some(FixedPiece::OpenPart);
        written
            .map(FixedPiece::Inline)
            .into_iter()
            .chain(gap)
            .collect()
    }

    fn is_inline(&self) -> bool {
        Self::INLINE_TAGS.contains(&self.tag) || self.is_custom()
    }

    fn is_custom(&self) -> bool {
        self.tag.contains('-')
    }

    fn written(&self, body: &str, holds_block: bool) -> Option<String> {
        (!body.trim().is_empty()).then(|| self.wrapped(body, holds_block))
    }

    fn wrapped(&self, body: &str, holds_block: bool) -> String {
        if self.tag == Self::LINK || self.is_custom() {
            return self.link(body);
        }
        if Self::KEPT_TAGS.contains(&self.tag) {
            return format!("<{0}>{body}</{0}>", self.tag);
        }
        if holds_block || self.is_inline() {
            return String::from(body);
        }
        format!("<{0}>{body}</{0}>", Self::PLAIN_BLOCK)
    }

    fn link(&self, body: &str) -> String {
        match self.attributes.get(Self::LINK_TARGET).map(|it| &it.value) {
            Some(AttributeValue::Static(target)) => {
                format!("<a href=\"{}\">{body}</a>", escape(target))
            }
            _ => String::from(body),
        }
    }
}
