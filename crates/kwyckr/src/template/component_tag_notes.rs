use super::nearest_name::NearestName;
use super::{ComponentRegistry, TemplateNode, TemplateNodeKind, TemplateProgram};

pub(crate) struct ComponentTagNotes {
    components: Vec<String>,
}

impl ComponentTagNotes {
    const SEPARATOR: char = '-';

    pub(crate) fn of<'a>(
        components: &'a ComponentRegistry,
        pages: impl Iterator<Item = &'a TemplateProgram>,
    ) -> Vec<String> {
        let names = Self {
            components: components.names().into_iter().collect(),
        };
        pages
            .chain(components.programs())
            .flat_map(|program| names.program_notes(program))
            .collect()
    }

    fn program_notes(&self, program: &TemplateProgram) -> Vec<String> {
        let mut notes = Vec::new();
        self.collect(program, &program.nodes, &mut notes);
        notes
    }

    fn collect(&self, program: &TemplateProgram, nodes: &[TemplateNode], notes: &mut Vec<String>) {
        for node in nodes {
            notes.extend(self.note(program, node));
            self.collect(program, node.kind.children().unwrap_or_default(), notes);
        }
    }

    fn note(&self, program: &TemplateProgram, node: &TemplateNode) -> Option<String> {
        let tag = Self::unknown_tag(&node.kind)?;
        let meant = self.meant_component(tag)?;
        let line = program.source[..node.range.start].matches('\n').count() + 1;
        Some(format!(
            "{}:{line}: <{tag}> is not a component of this project, so the page shows nothing for it unless a script defines that element. Write <{meant}> to use the component.",
            program.source_path
        ))
    }

    fn unknown_tag(kind: &TemplateNodeKind) -> Option<&str> {
        match kind {
            TemplateNodeKind::Element { tag, .. } => {
                Some(tag.as_str()).filter(|tag| tag.contains(Self::SEPARATOR))
            }
            _ => None,
        }
    }

    fn meant_component(&self, tag: &str) -> Option<&str> {
        self.components
            .iter()
            .find(|name| Self::lost_its_folder(name, tag))
            .map(String::as_str)
            .or_else(|| NearestName::one_mistake(tag, &self.components))
    }

    fn lost_its_folder(name: &str, tag: &str) -> bool {
        name.strip_suffix(tag)
            .is_some_and(|folder| folder.ends_with(Self::SEPARATOR))
    }
}
