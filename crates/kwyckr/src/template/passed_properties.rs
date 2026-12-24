use super::{ComponentRegistry, TemplateNode, TemplateNodeKind, TemplateProgram};
use std::collections::BTreeSet;

pub(crate) struct PassedProperties;

impl PassedProperties {
    pub(crate) fn names<'a>(
        components: &'a ComponentRegistry,
        pages: impl Iterator<Item = &'a TemplateProgram>,
    ) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for program in pages.chain(components.programs()) {
            Self::collect(&program.nodes, &mut names);
        }
        names
    }

    fn collect(nodes: &[TemplateNode], names: &mut BTreeSet<String>) {
        for node in nodes {
            names.extend(Self::passed(&node.kind));
            Self::collect(node.kind.children().unwrap_or_default(), names);
        }
    }

    fn passed(kind: &TemplateNodeKind) -> Vec<String> {
        match kind {
            TemplateNodeKind::Component { properties, .. } => properties.keys().cloned().collect(),
            _ => Vec::new(),
        }
    }
}
