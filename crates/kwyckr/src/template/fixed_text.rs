use super::fixed_element::FixedElement;
use super::fixed_piece::FixedPiece;
use super::fixed_places::FixedPlaces;
use super::slotted_children::SlottedChildren;
use super::{
    AttributeValue, ComponentRegistry, TemplateAttribute, TemplateNode, TemplateNodeKind, TextPart,
};
use std::collections::BTreeMap;
use std::rc::Rc;
use yckr_core::html_escape::escape;

pub(super) struct FixedText<'a> {
    components: &'a ComponentRegistry,
    places: FixedPlaces,
    preformatted: bool,
}

impl<'a> FixedText<'a> {
    const UNNAMED_SLOT: &'static str = "";
    const PREFORMATTED: &'static str = "pre";
    const HIDDEN: &'static str = "hidden";
    const LINE_BREAK: &'static str = "br";
    const PICTURE: &'static str = "img";
    const PICTURE_TEXT: &'static str = "alt";
    const LEFT_OUT_TAGS: [&'static str; 16] = [
        "audio", "canvas", "datalist", "dialog", "embed", "iframe", "math", "meter", "noscript",
        "object", "progress", "select", "style", "svg", "template", "textarea",
    ];

    pub(super) fn of_page(
        components: &'a ComponentRegistry,
        page: &[TemplateNode],
        layout: Option<&[TemplateNode]>,
    ) -> String {
        let mut text = Self {
            components,
            places: FixedPlaces::default(),
            preformatted: false,
        };
        let own = FixedElement::whole_page(text.nodes(page));
        match layout {
            Some(layout) => text.inside_layout(own, layout),
            None => own,
        }
    }

    fn inside_layout(&mut self, page: String, layout: &[TemplateNode]) -> String {
        self.places.outlet = Some(Rc::new(vec![FixedPiece::Block(page)]));
        let mut pieces = self.nodes(layout);
        pieces.extend(Self::taken(self.places.outlet.take()));
        FixedElement::whole_page(pieces)
    }

    fn nodes(&mut self, nodes: &[TemplateNode]) -> Vec<FixedPiece> {
        nodes.iter().flat_map(|node| self.node(node)).collect()
    }

    fn node(&mut self, node: &TemplateNode) -> Vec<FixedPiece> {
        match &node.kind {
            TemplateNodeKind::Element {
                tag,
                attributes,
                children,
                ..
            } => self.element(tag, attributes, children),
            TemplateNodeKind::Text(parts) => vec![self.text(parts)],
            TemplateNodeKind::Comment(_) => Vec::new(),
            TemplateNodeKind::Conditional { children, .. }
            | TemplateNodeKind::Iteration { children, .. }
            | TemplateNodeKind::CountedIteration { children, .. }
            | TemplateNodeKind::Switch { children, .. }
            | TemplateNodeKind::Case { children, .. } => self.open_part(children),
            TemplateNodeKind::Component { name, children, .. } => self.component(name, children),
            TemplateNodeKind::Slot(name) => {
                let name = name.as_deref().unwrap_or(Self::UNNAMED_SLOT);
                Self::taken(self.places.slots.remove(name))
            }
            TemplateNodeKind::Outlet => Self::taken(self.places.outlet.take()),
        }
    }

    fn taken(pieces: Option<Rc<Vec<FixedPiece>>>) -> Vec<FixedPiece> {
        pieces.map(Rc::unwrap_or_clone).unwrap_or_default()
    }

    fn open_part(&mut self, children: &[TemplateNode]) -> Vec<FixedPiece> {
        let places = self.places.clone();
        let pieces = self.nodes(children);
        self.places = places;
        let shows_text = pieces.iter().any(FixedPiece::may_show_text);
        shows_text
            .then_some(FixedPiece::OpenPart)
            .into_iter()
            .collect()
    }

    fn component(&mut self, name: &str, children: &[TemplateNode]) -> Vec<FixedPiece> {
        let Some(component) = self.components.get(name) else {
            return Vec::new();
        };
        let slots = self.slots(&SlottedChildren::split(children));
        let outer = std::mem::replace(&mut self.places.slots, slots);
        let pieces = self.nodes(&component.program().nodes);
        self.places.slots = outer;
        pieces
    }

    fn slots(&mut self, children: &SlottedChildren) -> BTreeMap<String, Rc<Vec<FixedPiece>>> {
        let unnamed = Rc::new(self.nodes(&children.unnamed));
        let mut slots = BTreeMap::from([(String::from(Self::UNNAMED_SLOT), unnamed)]);
        for (name, nodes) in &children.named {
            slots.insert(name.clone(), Rc::new(self.nodes(nodes)));
        }
        slots
    }

    fn element(
        &mut self,
        tag: &str,
        attributes: &BTreeMap<String, TemplateAttribute>,
        children: &[TemplateNode],
    ) -> Vec<FixedPiece> {
        if Self::LEFT_OUT_TAGS.contains(&tag) {
            return Vec::new();
        }
        match attributes.get(Self::HIDDEN).map(|it| &it.value) {
            Some(AttributeValue::Dynamic(_)) => self.open_part(children),
            Some(_) => Vec::new(),
            None => self.shown_element(tag, attributes, children),
        }
    }

    fn shown_element(
        &mut self,
        tag: &str,
        attributes: &BTreeMap<String, TemplateAttribute>,
        children: &[TemplateNode],
    ) -> Vec<FixedPiece> {
        match tag {
            Self::PICTURE => Self::picture_text(attributes).into_iter().collect(),
            Self::LINE_BREAK => vec![FixedPiece::Text(String::from("\n"))],
            _ => {
                let pieces = self.children(tag, children);
                FixedElement::new(tag, attributes).pieces(pieces)
            }
        }
    }

    fn children(&mut self, tag: &str, children: &[TemplateNode]) -> Vec<FixedPiece> {
        let outer = self.preformatted;
        self.preformatted = outer || tag == Self::PREFORMATTED;
        let pieces = self.nodes(children);
        self.preformatted = outer;
        pieces
    }

    fn picture_text(attributes: &BTreeMap<String, TemplateAttribute>) -> Option<FixedPiece> {
        match &attributes.get(Self::PICTURE_TEXT)?.value {
            AttributeValue::Static(text) => Some(FixedPiece::Inline(escape(text))),
            _ => None,
        }
    }

    fn text(&self, parts: &[TextPart]) -> FixedPiece {
        let mut text = String::new();
        for part in parts {
            match part {
                TextPart::Literal(literal, _) => text.push_str(literal),
                TextPart::Interpolation(_, _) => return FixedPiece::OpenText,
            }
        }
        FixedPiece::Text(escape(&self.spaced(text)))
    }

    fn spaced(&self, text: String) -> String {
        if self.preformatted {
            return text;
        }
        let mut spaced = String::with_capacity(text.len());
        for run in text.split_inclusive(|letter: char| letter.is_ascii_whitespace()) {
            Self::add_run(&mut spaced, run);
        }
        spaced
    }

    fn add_run(spaced: &mut String, run: &str) {
        let only_space = run.trim_matches(|letter: char| letter.is_ascii_whitespace());
        if only_space.is_empty() && spaced.ends_with([' ', '\n']) {
            return;
        }
        spaced.push_str(&run.replace(['\t', '\r'], " "));
    }
}
