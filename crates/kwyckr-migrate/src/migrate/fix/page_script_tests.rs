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
    const SCRIPT: &'static str = "// @ts-check\nexport default class extends Tac {\n  lamps = []\n  add() { this.lamps.push({ name: 'Desk' }) }\n}\n";
    const PLAIN: &'static str = "// @ts-check\nexport default class extends Tac {\n  lamps = [{ name: 'Desk' }, { name: 'Floor' }]\n}\n";
    const SERVICE: &'static str = "// @ts-check\n@Service()\n@Lifetime({\"value\":\"prototype\"})\nexport default class LampListService {\n  lamps = [{ name: 'Desk' }, { name: 'Floor' }]\n}\n";
    const LIST: &'static str = "client/components/lamp/list";
    const MOVED: &'static str = "client/services/LampListService.js";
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

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.folder.path().join(relative)).expect("file text")
    }

    fn with(view: &str, script: &str) -> Self {
        let project = Self::new(Self::STEMS[0]);
        project.write(&format!("{}/tac.html", Self::LIST), view);
        project.write(&format!("{}/tac.js", Self::LIST), script);
        project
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
fn each_component_script_the_fix_leaves_is_a_counted_manual_step() {
    let project = ScriptedProject::new(ScriptedProject::STEMS[0]);
    project.write("client/components/shop/hero/tac.html", "<p>{title}</p>\n");
    for folder in ["lamp/list", "shop/hero"] {
        project.write(
            &format!("client/components/{folder}/tac.js"),
            ScriptedProject::SCRIPT,
        );
    }
    for folder in ["lamp/list", "shop/hero"] {
        let script = format!("client/components/{folder}/tac.js");
        assert_eq!(project.steps_for(&script), 1);
    }
    let steps = project.plan().manual_step_count();
    let text = project.fix();
    assert_eq!(text.matches("\nmanual   ").count(), steps, "{text}");
    assert!(text.contains(&format!("{steps} manual step(s)")), "{text}");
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

#[test]
fn a_script_with_plain_values_becomes_the_service_its_view_reads() {
    let project = ScriptedProject::with(
        "<loop :for=\"let lamp of lamps\"><p class=\"lamps\">lamps {lamp.name}</p></loop>\n",
        ScriptedProject::PLAIN,
    );
    let text = project.fix();
    assert!(text.contains(" 0 manual step(s)"), "{text}");
    assert!(!project.has("client/components/lamp/list/tac.js"), "{text}");
    assert_eq!(
        project.read(ScriptedProject::MOVED),
        ScriptedProject::SERVICE
    );
    assert_eq!(
        project.read("client/components/lamp/list/view.html"),
        "<loop :for=\"let lamp of lampList.lamps\"><p class=\"lamps\">lamps {lamp.name}</p></loop>\n"
    );
    assert_eq!(project.component_failure(), "");
    let again = project.plan();
    assert_eq!([again.change_count(), again.move_count()], [0, 0]);
    assert_eq!(again.manual_step_count(), 0);
}

#[test]
fn every_plain_field_of_a_script_is_read_from_the_service() {
    let project = ScriptedProject::with(
        "<p :title=\"title\" on:click=\"open = !open\">{title} {year} {open ? 'title' : lamp.title}</p>\n",
        "export default class Lamps extends Tac {\n  title = 'Lamps'\n  /** @type {number} */\n  year = new Date()\n    .getFullYear();\n  open = false\n}\n",
    );
    let text = project.fix();
    assert!(text.contains(" 0 manual step(s)"), "{text}");
    assert_eq!(
        project.read("client/components/lamp/list/view.html"),
        "<p :title=\"lampList.title\" on:click=\"lampList.open = !lampList.open\">{lampList.title} {lampList.year} {lampList.open ? 'title' : lamp.title}</p>\n"
    );
}

#[test]
fn a_script_or_view_with_an_unclear_meaning_stays_as_a_manual_step() {
    let plain = ScriptedProject::PLAIN;
    let read = "<p>{lamps.length}</p>\n";
    for (view, script) in [
        ("<p>Lamps</p>\n", plain),
        (
            "<loop :for=\"let lamps of lamps\"><p>{lamps}</p></loop>\n",
            plain,
        ),
        ("<p>{lamps.map(lamps => lamps)}</p>\n", plain),
        ("<p>{lamps.length}{lampList}</p>\n", plain),
        ("<p :title='lamps'>{lamps.length}</p>\n", plain),
        ("<!-- {lamps} --><p>{lamps.length}</p>\n", plain),
        ("<p>2 < 3 {lamps.length}</p>\n", plain),
        (
            read,
            "export default class extends Tac {\n  lamps = fetch('/lamps')\n}\n",
        ),
        (
            read,
            "export default class extends Tac {\n  lamps = () => []\n}\n",
        ),
        (
            read,
            "export default class extends Shelf {\n  lamps = []\n}\n",
        ),
        (
            read,
            "export default class extends Tac {\n  @onMount\n  lamps = []\n}\n",
        ),
        (
            read,
            "const size = 1\nexport default class extends Tac {\n  lamps = [size]\n}\n",
        ),
        (
            read,
            "export default class extends Tac {\n  lamps = []\n}\nstart()\n",
        ),
        (
            read,
            "export default class extends Tac {\n  lamps = 'a'\n  add() {}\n}\n",
        ),
    ] {
        let project = ScriptedProject::with(view, script);
        assert_eq!(
            project.steps_for("client/components/lamp/list/tac.js"),
            1,
            "{view}{script}"
        );
        project.fix();
        assert_eq!(project.read("client/components/lamp/list/tac.js"), script);
        assert_eq!(project.read("client/components/lamp/list/view.html"), view);
    }
}

#[test]
fn a_script_stays_when_another_file_decides_its_meaning() {
    for (relative, contents) in [
        ("client/services/LampListService.ts", "export {}\n"),
        ("client/components/lamp/list/tac.ts", "export {}\n"),
        ("client/pages/tac.html", "<lamp-list :lamps=\"[]\" />\n"),
        (
            "client/shared/scripts/sizes.js",
            "import Lamps from '../../components/lamp/list/tac.js'\n",
        ),
    ] {
        let project = ScriptedProject::with(ScriptedProject::VIEW, ScriptedProject::PLAIN);
        project.write(relative, contents);
        let script = "client/components/lamp/list/tac.js";
        assert_eq!(project.steps_for(script), 1, "{relative}");
        project.fix();
        assert_eq!(project.read(script), ScriptedProject::PLAIN, "{relative}");
    }
}

#[test]
fn one_run_also_moves_the_markup_of_a_page_whose_components_have_scripts() {
    for script in [ScriptedProject::PLAIN, ScriptedProject::SCRIPT] {
        let project = ScriptedProject::with(ScriptedProject::VIEW, script);
        project.write("client/components/shelf/tac.html", "<p>Shelf</p>\n");
        project.write(
            "client/pages/tac.html",
            "<main><shelf /><lamp-list /></main>\n",
        );
        let text = project.fix();
        assert_eq!(
            project.read("client/pages/view.html"),
            "<page-home />\n",
            "{text}"
        );
        assert_eq!(project.plan().change_count(), 0, "{text}");
    }
}
