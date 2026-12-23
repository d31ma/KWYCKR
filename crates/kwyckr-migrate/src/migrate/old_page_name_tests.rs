use super::fix::{MigrationFix, MigrationFixPlan};
use super::{MigrationAnalysis, MigrationFinding, MigrationStatus};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use tempfile::TempDir;
use yckr_core::one_test_per_case;

struct NamedProject {
    folder: TempDir,
}

impl NamedProject {
    const OLD: &'static str = "tac";
    const CURRENT: &'static str = "view";
    const RENAMED: &'static str = "page.old_name";
    const SCRIPT_LANGUAGES: [&'static str; 8] =
        ["js", "ts", "rs", "kt", "swift", "cs", "dart", "py"];
    const FILES: [(&'static str, &'static str, &'static str); 4] = [
        ("client/pages", "html", "<hero />\n"),
        ("client/pages/blog/_slug", "html", "<hero />\n"),
        (
            "client/components/hero",
            "html",
            "<section>Hero</section>\n",
        ),
        ("client/components/hero", "css", "section { margin: 0; }\n"),
    ];

    fn empty() -> Self {
        Self {
            folder: tempfile::tempdir().expect("project"),
        }
    }

    fn named(stem: &str) -> Self {
        let project = Self::empty();
        for (folder, extension, contents) in Self::FILES {
            project.write(&format!("{folder}/{stem}.{extension}"), contents);
        }
        project
    }

    fn large(stem: &str) -> Self {
        let project = Self::empty();
        for number in 0..40 {
            let component = format!("client/components/area{}/part{number}", number % 5);
            project.write(
                &format!("{component}/{stem}.html"),
                &format!("<p>Part {number}</p>\n"),
            );
            project.write(
                &format!("{component}/{stem}.css"),
                &format!("p {{ margin: {number}px; }}\n"),
            );
            project.write(
                &format!("client/pages/part{number}/_id/{stem}.html"),
                &format!("<area{}-part{number} />\n", number % 5),
            );
        }
        project
    }

    fn root(&self) -> &Path {
        self.folder.path()
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root().join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, contents).expect("file");
    }

    fn has(&self, relative: &str) -> bool {
        self.root().join(relative).exists()
    }

    fn snapshot(&self) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        let mut pending = vec![self.root().to_path_buf()];
        while let Some(folder) = pending.pop() {
            for entry in fs::read_dir(folder).expect("folder") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    let relative = path.strip_prefix(self.root()).expect("inside");
                    let name = relative.to_string_lossy().replace('\\', "/");
                    files.insert(name, fs::read_to_string(&path).expect("text"));
                }
            }
        }
        files
    }

    fn plan(&self) -> MigrationFixPlan {
        MigrationFix::plan(self.root()).expect("plan")
    }

    fn fix(&self) -> String {
        let plan = self.plan();
        plan.write(self.root()).expect("write");
        plan.to_text(true)
    }

    fn planned(&self) -> [usize; 4] {
        let plan = self.plan();
        [
            plan.change_count(),
            plan.move_count(),
            plan.delete_count(),
            plan.manual_step_count(),
        ]
    }

    fn findings(&self) -> Vec<MigrationFinding> {
        MigrationAnalysis::check(self.root())
            .expect("check")
            .findings
    }

    fn renamed(&self) -> Vec<MigrationFinding> {
        let findings = self.findings().into_iter();
        findings
            .filter(|finding| finding.feature == Self::RENAMED)
            .collect()
    }
}

#[test]
fn the_fix_gives_every_old_page_file_its_current_name_and_keeps_its_text() {
    let project = NamedProject::named(NamedProject::OLD);
    let text = project.fix();
    let current = NamedProject::named(NamedProject::CURRENT);
    assert_eq!(project.snapshot(), current.snapshot());
    assert!(
        text.contains("moved    client/pages/tac.html -> client/pages/view.html"),
        "{text}"
    );
    assert_eq!(project.planned(), [0; 4]);
}

#[test]
fn one_run_renames_every_page_file_of_a_large_project() {
    let project = NamedProject::large(NamedProject::OLD);
    assert_eq!(project.planned(), [0, 120, 0, 0]);
    project.fix();
    let current = NamedProject::large(NamedProject::CURRENT);
    assert_eq!(project.snapshot(), current.snapshot());
    assert_eq!(project.planned(), [0; 4]);
    assert!(project.renamed().is_empty());
}

#[test]
fn a_project_with_the_current_names_is_left_unchanged() {
    for project in [
        NamedProject::named(NamedProject::CURRENT),
        NamedProject::large(NamedProject::CURRENT),
    ] {
        let before = project.snapshot();
        assert_eq!(project.planned(), [0; 4]);
        project.fix();
        assert_eq!(project.snapshot(), before);
        assert!(project.renamed().is_empty());
    }
}

#[test]
fn the_check_names_every_old_page_file_and_the_command_that_renames_it() {
    let found = NamedProject::named(NamedProject::OLD).renamed();
    assert_eq!(found.len(), NamedProject::FILES.len(), "{found:?}");
    let page = found
        .iter()
        .find(|finding| finding.source == "client/pages/tac.html")
        .expect("page finding");
    assert_eq!(page.status, MigrationStatus::Changed);
    let action = page.action.as_deref().unwrap_or_default();
    assert!(action.contains("yckr --kw migrate fix --write"), "{action}");
    assert!(action.contains("client/pages/view.html"), "{action}");
}

#[test]
fn the_check_finds_the_components_of_an_old_project() {
    let findings = NamedProject::named(NamedProject::OLD).findings();
    let refused = findings
        .iter()
        .find(|finding| finding.status == MigrationStatus::Unsupported);
    assert!(refused.is_none(), "{findings:?}");
}

#[test]
fn the_check_refuses_a_component_file_under_two_names() {
    let project = NamedProject::named(NamedProject::CURRENT);
    project.write("client/components/hero/tac.html", "<p>Old</p>\n");
    let findings = project.findings();
    let refused = findings
        .iter()
        .find(|finding| finding.feature == "view.compile.KW1401")
        .expect("two names");
    assert_eq!(
        refused.action.as_deref(),
        Some("Keep view.html and delete tac.html.")
    );
}

#[test]
fn a_page_file_under_two_names_stays_with_a_manual_step() {
    let project = NamedProject::named(NamedProject::CURRENT);
    project.write("client/components/hero/tac.html", "<p>Old</p>\n");
    let text = project.fix();
    assert!(
        text.contains("manual   client/components/hero/tac.html"),
        "{text}"
    );
    assert!(
        text.contains("Keep 'client/components/hero/view.html'"),
        "{text}"
    );
    assert!(project.has("client/components/hero/tac.html"));
}

fn an_old_script_is_renamed_and_its_steps_use_the_new_name(extension: &str) {
    let project = NamedProject::named(NamedProject::OLD);
    let old = format!("client/components/hero/tac.{extension}");
    project.write(&old, "class Hero {}\nclass Other {}\n");
    let findings = project.findings();
    let finding = findings.iter().find(|finding| finding.source == old);
    let status = finding.map(|finding| finding.status);
    assert!(status.is_some(), "{findings:?}");
    assert_ne!(status, Some(MigrationStatus::Supported), "{findings:?}");
    let text = project.fix();
    assert!(!project.has(&old), "{text}");
    assert!(
        project.has(&format!("client/components/hero/view.{extension}")),
        "{text}"
    );
    assert!(!text.contains(&format!("manual   {old}")), "{text}");
}

one_test_per_case!(
    old_scripts,
    an_old_script_is_renamed_and_its_steps_use_the_new_name,
    all NamedProject::SCRIPT_LANGUAGES,
    [
        javascript => NamedProject::SCRIPT_LANGUAGES[0],
        typescript => NamedProject::SCRIPT_LANGUAGES[1],
        rust => NamedProject::SCRIPT_LANGUAGES[2],
        kotlin => NamedProject::SCRIPT_LANGUAGES[3],
        swift => NamedProject::SCRIPT_LANGUAGES[4],
        csharp => NamedProject::SCRIPT_LANGUAGES[5],
        dart => NamedProject::SCRIPT_LANGUAGES[6],
        python => NamedProject::SCRIPT_LANGUAGES[7],
    ]
);

#[test]
fn an_old_script_that_another_file_imports_stays_with_a_manual_step() {
    let project = NamedProject::named(NamedProject::OLD);
    project.write("client/components/hero/tac.js", "export const size = 1\n");
    project.write(
        "client/services/HeroService.js",
        "import { size } from '../components/hero/tac.js'\n@Service()\nexport default class HeroService { width = size }\n",
    );
    let text = project.fix();
    assert!(project.has("client/components/hero/tac.js"), "{text}");
    assert!(
        text.contains("manual   client/components/hero/tac.js"),
        "{text}"
    );
    assert!(text.contains("client/services/HeroService.js"), "{text}");
}

#[test]
fn files_outside_the_page_and_component_folders_keep_their_names() {
    let project = NamedProject::named(NamedProject::CURRENT);
    project.write("client/shared/styles/tac.css", "p { margin: 0; }\n");
    assert_eq!(project.planned(), [0; 4]);
    assert!(project.renamed().is_empty());
}
