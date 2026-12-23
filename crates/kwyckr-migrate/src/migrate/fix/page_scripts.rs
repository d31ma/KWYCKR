use super::super::old_page_name::OldPageName;
use super::super::page_name::PageName;
use super::super::{is_component_companion, service_destination};
use super::page_sources::PageSources;
use super::renames::RoleRename;
use super::{ManualStep, MigrationFix};
use std::fs;
use std::path::Path;

pub(super) struct PageScripts<'a> {
    root: &'a Path,
    sources: &'a [String],
}

impl<'a> PageScripts<'a> {
    const COMPONENTS: &'static str = "client/components/";
    const PAGES: &'static str = "client/pages/";

    pub(super) fn steps(
        root: &'a Path,
        sources: &'a [String],
        taken: &[String],
    ) -> Vec<ManualStep> {
        let scripts = Self { root, sources };
        sources
            .iter()
            .filter(|source| !taken.contains(source))
            .filter_map(|source| scripts.step(source))
            .collect()
    }

    fn step(&self, source: &str) -> Option<ManualStep> {
        let (folder, name) = source.rsplit_once('/')?;
        self.component_step(source, name)
            .or_else(|| self.page_step(source, folder, name))
    }

    fn component_step(&self, source: &str, name: &str) -> Option<ManualStep> {
        let kinds = [Self::is_script(name), is_component_companion(name)];
        let wanted = [source.starts_with(Self::COMPONENTS), kinds.contains(&true)];
        (wanted == [true, true]).then(|| self.component_action(source, name))
    }

    fn component_action(&self, source: &str, name: &str) -> ManualStep {
        let destination = service_destination(source, name);
        let class = destination
            .rsplit('/')
            .next()
            .and_then(|file| file.split('.').next())
            .unwrap_or_default();
        let instance = Self::instance_name(class);
        let action = format!(
            "Move the code to {destination}, name the class {class} and annotate it @Service(), and address its members from the view as {{{instance}.<member>}} (ADR 0030).{}",
            self.importer_action(source)
        );
        ManualStep::new(
            source,
            String::from(
                "A component has no script (KW1310): its behaviour is a service. The fix cannot tell which names in the view belong to this script, so it leaves the file and its name unchanged.",
            ),
            action,
        )
    }

    fn instance_name(class: &str) -> String {
        let name = class.strip_suffix("Service").unwrap_or(class);
        let first: String = name.chars().take(1).collect();
        let rest: String = name.chars().skip(1).collect();
        format!("{}{rest}", first.to_lowercase())
    }

    fn page_step(&self, source: &str, folder: &str, name: &str) -> Option<ManualStep> {
        let page = [
            source.starts_with(Self::PAGES),
            Self::is_script(name),
            self.is_read_with_the_page(folder, name),
        ];
        (page == [true, true, false]).then(|| {
            ManualStep::new(
                source,
                String::from(
                    "A page folder holds only view.html (KW1309), so the fix leaves this script and its name unchanged.",
                ),
                format!(
                    "Move what the script does into a service under client/services/ that a component addresses (ADR 0030).{}",
                    self.importer_action(source)
                ),
            )
        })
    }

    fn is_read_with_the_page(&self, folder: &str, name: &str) -> bool {
        let view = OldPageName::on_disk(self.root, folder, PageName::VIEW_EXTENSION);
        let script = OldPageName::on_disk(self.root, folder, PageSources::SCRIPT);
        let checks = [
            self.root.join(view).exists(),
            script == format!("{folder}/{name}"),
        ];
        checks == [true, true]
    }

    fn is_script(name: &str) -> bool {
        PageName::extension(name)
            .is_some_and(|extension| MigrationFix::LANGUAGES.contains(&extension))
    }

    fn importer_action(&self, source: &str) -> String {
        self.sources
            .iter()
            .filter(|importer| *importer != source)
            .find(|importer| self.imports(importer, source))
            .map(|importer| format!(" '{importer}' imports this file, so change its import too."))
            .unwrap_or_default()
    }

    fn imports(&self, importer: &str, source: &str) -> bool {
        let text = fs::read_to_string(self.root.join(importer)).unwrap_or_default();
        let module = source.rsplit_once('.').map_or(source, |(module, _)| module);
        let (folder, name) = module.rsplit_once('/').unwrap_or(("", module));
        let parent = folder.rsplit('/').next().unwrap_or(folder);
        let beside = importer.rsplit_once('/').map(|(place, _)| place) == Some(folder);
        let paths = [
            Some(format!("{parent}/{name}")),
            beside.then(|| format!("./{name}")),
        ];
        paths
            .iter()
            .flatten()
            .any(|path| !RoleRename::word_positions(&text, path).is_empty())
    }
}
