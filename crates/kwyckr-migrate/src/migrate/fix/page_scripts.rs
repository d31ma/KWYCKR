use super::super::old_page_name::OldPageName;
use super::super::page_name::PageName;
use super::super::{is_component_companion, portable_path, service_destination, view_sources};
use super::page_sources::PageSources;
use super::renames::RoleRename;
use super::script_service::ScriptService;
use super::{ManualStep, MigrationFix};
use std::fs;
use std::path::Path;

pub(super) struct PageScripts<'a> {
    root: &'a Path,
    sources: &'a [String],
    changed: &'a [String],
    views: Vec<(String, String)>,
    pub(super) services: Vec<ScriptService>,
    pub(super) manual_steps: Vec<ManualStep>,
}

impl<'a> PageScripts<'a> {
    const CLIENT: &'static str = "client";
    const COMPONENTS: &'static str = "client/components/";
    const PAGES: &'static str = "client/pages/";

    pub(super) fn plan(
        root: &'a Path,
        sources: &'a [String],
        changed: &'a [String],
        taken: &[String],
    ) -> Self {
        let mut scripts = Self {
            root,
            sources,
            changed,
            views: Self::read_views(root),
            services: Vec::new(),
            manual_steps: Vec::new(),
        };
        sources
            .iter()
            .filter(|source| !taken.contains(source))
            .for_each(|source| scripts.add(source));
        scripts
    }

    pub(super) fn is_allowed_move(from: &str, to: &str) -> bool {
        let name = from.rsplit('/').next().unwrap_or(from);
        let checks = [
            from.starts_with(Self::COMPONENTS),
            Self::is_script(name),
            service_destination(from, name) == to,
        ];
        !checks.contains(&false)
    }

    fn read_views(root: &Path) -> Vec<(String, String)> {
        view_sources(&root.join(Self::CLIENT))
            .iter()
            .filter_map(|path| {
                let relative = portable_path(path.strip_prefix(root).unwrap_or(path));
                Some((relative, fs::read_to_string(path).ok()?))
            })
            .collect()
    }

    fn add(&mut self, source: &str) {
        let service = self.service(source);
        let step = service.is_none().then(|| self.step(source)).flatten();
        self.services.extend(service);
        self.manual_steps.extend(step);
    }

    fn service(&self, source: &str) -> Option<ScriptService> {
        let (_, name) = source.rsplit_once('/')?;
        let destination = service_destination(source, name);
        let imported = self.importer(source).is_some();
        let movable = [Self::is_allowed_move(source, &destination), imported];
        (movable == [true, false]).then_some(())?;
        let service = ScriptService::plan(self.root, source, &destination, &self.views)?;
        let waits = service
            .changes
            .iter()
            .any(|change| self.changed.contains(&change.source));
        (!waits).then_some(service)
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
        let instance = yckr_core::instance_name::instance_name(class);
        let action = format!(
            "Move the code to {destination}, name the class {class} and annotate it @Service(), and address its members from the view as {{{instance}.<member>}} (ADR 0030).{} If the script holds plain values only, run 'yckr --kw migrate fix --write' again first.",
            self.importer_action(source)
        );
        ManualStep::new(
            source,
            String::from(
                "A component has no script (KW1310): its behaviour is a service, and yckr --kw bundle refuses this file. The fix converts only a script that holds plain values which the view alone reads, and only when no other fix changes the same files, so it leaves this file and its name unchanged.",
            ),
            action,
        )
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
        self.importer(source)
            .map(|importer| format!(" '{importer}' imports this file, so change its import too."))
            .unwrap_or_default()
    }

    fn importer(&self, source: &str) -> Option<&String> {
        self.sources
            .iter()
            .filter(|importer| *importer != source)
            .find(|importer| self.imports(importer, source))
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
