use super::{MigrationFix, MigrationFixPlan};
use crate::template::ComponentRegistry;
use std::fs;
use tempfile::TempDir;
use yckr_core::one_test_per_case;

struct ScriptedProject {
    folder: TempDir,
}

impl ScriptedProject {
    const LANGUAGES: [&'static str; 8] = ["js", "ts", "rs", "kt", "swift", "cs", "dart", "py"];
    const STEMS: [&'static str; 2] = ["tac", "view"];
    const SCRIPT: &'static str = "// @ts-check\nexport default class extends Tac {\n  lamps = [{ name: 'Desk' }, { name: 'Floor' }]\n}\n";
    const VIEW: &'static str =
        "<loop :for=\"lamp of lamps\"><p :key=\"lamp.name\">{lamp.name}</p></loop>\n";

    fn new(stem: &str) -> Self {
        let project = Self {
            folder: tempfile::tempdir().expect("project"),
        };
        project.write(&format!("client/pages/{stem}.html"), "<lamp-list />\n");
        project.write(
            &format!("client/components/lamp/list/{stem}.html"),
            Self::VIEW,
        );
        project
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.folder.path().join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, contents).expect("file");
    }

    fn has(&self, relative: &str) -> bool {
        self.folder.path().join(relative).exists()
    }

    fn plan(&self) -> MigrationFixPlan {
        MigrationFix::plan(self.folder.path()).expect("plan")
    }

    fn fix(&self) -> String {
        let plan = self.plan();
        plan.write(self.folder.path()).expect("write");
        plan.to_text(true)
    }

    fn component_failure(&self) -> String {
        ComponentRegistry::discover(self.folder.path())
            .err()
            .map(|failure| failure.to_string())
            .unwrap_or_default()
    }

    fn steps_for(&self, source: &str) -> usize {
        let plan = self.plan();
        plan.manual_steps
            .iter()
            .filter(|step| step.source == source)
            .count()
    }
}

fn an_old_component_script_stays_and_is_a_manual_step(extension: &str) {
    let project = ScriptedProject::new(ScriptedProject::STEMS[0]);
    let script = format!("client/components/lamp/list/tac.{extension}");
    project.write(&script, ScriptedProject::SCRIPT);
    let text = project.fix();
    assert!(project.has(&script), "{text}");
    assert!(
        !project.has(&format!("client/components/lamp/list/view.{extension}")),
        "{text}"
    );
    assert!(text.contains(&format!("manual   {script}")), "{text}");
    assert!(
        text.contains(&format!("client/services/LampListService.{extension}")),
        "{text}"
    );
    assert!(text.contains("{lampList.<member>}"), "{text}");
    assert!(!text.contains(" 0 manual step(s)"), "{text}");
    assert_eq!(project.component_failure(), "");
    assert_ne!(project.steps_for(&script), 0);
}

one_test_per_case!(
    old_component_scripts,
    an_old_component_script_stays_and_is_a_manual_step,
    all ScriptedProject::LANGUAGES,
    [
        javascript => ScriptedProject::LANGUAGES[0],
        typescript => ScriptedProject::LANGUAGES[1],
        rust => ScriptedProject::LANGUAGES[2],
        kotlin => ScriptedProject::LANGUAGES[3],
        swift => ScriptedProject::LANGUAGES[4],
        csharp => ScriptedProject::LANGUAGES[5],
        dart => ScriptedProject::LANGUAGES[6],
        python => ScriptedProject::LANGUAGES[7],
    ]
);

#[test]
fn each_component_script_is_one_counted_manual_step() {
    let project = ScriptedProject::new(ScriptedProject::STEMS[0]);
    project.write("client/components/shop/hero/tac.html", "<p>{title}</p>\n");
    for folder in ["lamp/list", "shop/hero"] {
        project.write(
            &format!("client/components/{folder}/tac.js"),
            ScriptedProject::SCRIPT,
        );
    }
    assert_eq!(project.plan().manual_step_count(), 2);
    let text = project.fix();
    assert!(text.contains("2 manual step(s)"), "{text}");
    assert_eq!(project.plan().manual_step_count(), 2);
}

#[test]
fn a_component_script_the_compiler_refuses_is_a_manual_step() {
    for name in ["view.js", "tachyon-island.js"] {
        let project = ScriptedProject::new(ScriptedProject::STEMS[1]);
        let script = format!("client/components/lamp/list/{name}");
        project.write(&script, ScriptedProject::SCRIPT);
        assert!(project.component_failure().contains("KW1310"));
        assert_eq!(project.steps_for(&script), 1, "{name}");
    }
}

#[test]
fn a_page_script_that_stays_keeps_its_name_and_has_one_step() {
    for stem in ScriptedProject::STEMS {
        for extension in ["js", "ts"] {
            let project = ScriptedProject::new(stem);
            project.write(
                &format!("client/pages/about/{stem}.html"),
                "<lamp-list />\n",
            );
            let script = format!("client/pages/{stem}.{extension}");
            project.write(&script, "document.title = 'Lamps'\n");
            assert_eq!(project.steps_for(&script), 1, "{script}");
            let text = project.fix();
            assert!(project.has(&script), "{text}");
        }
    }
}

#[test]
fn a_project_without_scripts_has_no_manual_step() {
    let project = ScriptedProject::new(ScriptedProject::STEMS[0]);
    assert_eq!(project.plan().manual_step_count(), 0);
}
