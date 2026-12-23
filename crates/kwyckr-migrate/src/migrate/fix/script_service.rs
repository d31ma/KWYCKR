use super::super::old_page_name::OldPageName;
use super::super::page_name::PageName;
use super::edits::TextEdit;
use super::plain_script::PlainScript;
use super::renames::FileMove;
use super::view_names::ViewNames;
use super::{FileChange, MigrationFix};
use std::fs;
use std::path::Path;

pub(super) struct ScriptService {
    pub(super) changes: [FileChange; 2],
    pub(super) file_move: FileMove,
}

impl ScriptService {
    const LANGUAGE: &'static str = "js";
    const COMPONENTS: &'static str = "client/components/";

    pub(super) fn plan(
        root: &Path,
        script: &str,
        destination: &str,
        views: &[(String, String)],
    ) -> Option<Self> {
        let (folder, name) = script.rsplit_once('/')?;
        (PageName::extension(name) == Some(Self::LANGUAGE)).then_some(())?;
        let (service, _) = destination.rsplit_once('.')?;
        Self::is_free(root, folder, service).then_some(())?;
        let class = service.rsplit('/').next()?;
        let instance = yckr_core::instance_name::instance_name(class);
        let source = fs::read_to_string(root.join(script)).ok()?;
        let plain = PlainScript::read(&source, class)?;
        let view = OldPageName::on_disk(root, folder, PageName::VIEW_EXTENSION);
        let (_, markup) = views.iter().find(|(relative, _)| *relative == view)?;
        let hidden = Self::is_given_a_field(folder, &plain.fields, views);
        (!hidden).then_some(())?;
        let reads = ViewNames::edits(markup, &plain.fields, &instance)?;
        Some(Self {
            changes: [
                Self::script_change(script, source, &plain.edit, class),
                Self::view_change(&view, markup, &reads, &instance),
            ],
            file_move: FileMove {
                from: String::from(script),
                to: String::from(destination),
            },
        })
    }

    fn is_free(root: &Path, folder: &str, service: &str) -> bool {
        let services = MigrationFix::LANGUAGES
            .iter()
            .map(|extension| format!("{service}.{extension}"));
        let taken = services.into_iter().any(|path| root.join(path).exists());
        let names = MigrationFix::LANGUAGES
            .iter()
            .chain([&PageName::VIEW_EXTENSION])
            .flat_map(|extension| {
                [PageName::OLD_STEM, PageName::CURRENT_STEM]
                    .map(|stem| format!("{folder}/{stem}.{extension}"))
            });
        let one_view_and_one_script = names.filter(|path| root.join(path).exists()).count() == 2;
        [taken, one_view_and_one_script] == [false, true]
    }

    fn is_given_a_field(folder: &str, fields: &[String], views: &[(String, String)]) -> bool {
        let component = folder.strip_prefix(Self::COMPONENTS).unwrap_or(folder);
        let tag = format!("<{}", component.replace('/', "-"));
        views
            .iter()
            .flat_map(|(_, source)| source.split(tag.as_str()).skip(1))
            .any(|rest| fields.iter().any(|field| Self::tag_names(rest, field)))
    }

    fn tag_names(rest: &str, field: &str) -> bool {
        let tag = rest.split('>').next().unwrap_or(rest);
        tag.to_ascii_lowercase()
            .contains(&field.to_ascii_lowercase())
    }

    fn script_change(script: &str, source: String, edit: &TextEdit, class: &str) -> FileChange {
        let note = format!(
            "Made the component's script the service {class}, one for each component instance (ADR 0030)."
        );
        FileChange::edited(script, source, std::slice::from_ref(edit), vec![note])
    }

    fn view_change(view: &str, markup: &str, reads: &[TextEdit], instance: &str) -> FileChange {
        let note = format!("The view reads its values from the service as {instance} (ADR 0030).");
        FileChange::edited(view, String::from(markup), reads, vec![note])
    }
}
