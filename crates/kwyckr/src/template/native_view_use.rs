use super::model::{AttributeValue, TemplateAttribute, TextPart};
use super::{TemplateNode, TemplateNodeKind};
use std::collections::BTreeMap;

pub(crate) struct NativeViewUse<'node> {
    pub(crate) node: &'node TemplateNode,
    pub(crate) service: String,
    pub(crate) view: String,
    pub(crate) has_content: bool,
}

impl<'node> NativeViewUse<'node> {
    pub(crate) const TAG: &'static str = "native-view";
    const VIEW_ATTRIBUTE: &'static str = "view";
    const MEMBER_SEPARATOR: char = '.';

    pub(crate) fn all_in(nodes: &'node [TemplateNode]) -> Vec<NativeViewUse<'node>> {
        let mut found = Vec::new();
        Self::visit(nodes, &mut found);
        found
    }

    fn visit(nodes: &'node [TemplateNode], found: &mut Vec<NativeViewUse<'node>>) {
        for node in nodes {
            found.extend(Self::read(node));
            Self::visit(node.kind.children().unwrap_or_default(), found);
        }
    }

    fn read(node: &'node TemplateNode) -> Option<NativeViewUse<'node>> {
        let TemplateNodeKind::Element {
            tag,
            attributes,
            children,
            ..
        } = &node.kind
        else {
            return None;
        };
        (tag == Self::TAG).then(|| Self::from_parts(node, attributes, children))
    }

    fn from_parts(
        node: &'node TemplateNode,
        attributes: &BTreeMap<String, TemplateAttribute>,
        children: &[TemplateNode],
    ) -> NativeViewUse<'node> {
        let written = Self::text_of(attributes.get(Self::VIEW_ATTRIBUTE));
        let (service, view) = Self::split(&written);
        NativeViewUse {
            node,
            service,
            view,
            has_content: children.iter().any(Self::is_content),
        }
    }

    fn split(written: &str) -> (String, String) {
        written
            .split_once(Self::MEMBER_SEPARATOR)
            .map(|(service, view)| (service.to_owned(), view.to_owned()))
            .unwrap_or_default()
    }

    fn text_of(attribute: Option<&TemplateAttribute>) -> String {
        match attribute.map(|attribute| &attribute.value) {
            Some(AttributeValue::Static(text)) => text.clone(),
            _ => String::new(),
        }
    }

    fn is_content(node: &TemplateNode) -> bool {
        match &node.kind {
            TemplateNodeKind::Text(parts) => !parts.iter().all(TextPart::is_blank),
            TemplateNodeKind::Comment(_) => false,
            _ => true,
        }
    }
}
