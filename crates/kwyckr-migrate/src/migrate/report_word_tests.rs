use super::fix::MigrationFix;
use super::{MigrationAnalysis, MigrationFinding};
use std::fs;
use tempfile::TempDir;

struct ReportedProject {
    folder: TempDir,
}

impl ReportedProject {
    const OLD_WORDS: [&'static str; 6] = ["ty", "tac", "yon", "fylo", "tachyon", "dyckr"];
    const OLD_COMMAND: &'static str = "ty start";
    const FILES: [(&'static str, &'static str); 9] = [
        ("client/pages/view.html", "<lamp />\n"),
        ("client/components/lamp/view.html", "<p>Lamp</p>\n"),
        (
            "client/services/LampService.js",
            "@Service()\nexport default class LampService {}\n",
        ),
        ("server/application.json", "{\"yon\":{},\"tac\":{}}\n"),
        ("server/routes/yon.html", "<p>Old</p>\n"),
        (
            "server/routes/lamps/yon.js",
            "export class Handler { GET() {} }\n",
        ),
        ("client/pages/about/yon.css", "p { margin: 0; }\n"),
        (
            ".env",
            "YON_PORT=1\nYON_PROFILE=a\nYON_EGRESS_ENFORCEMENT=os\nlamp_url=b\n",
        ),
        (".env.example", "YON_PORT=1\nYON_PROFILE=a\nlamp_url=b\n"),
    ];

    fn new() -> Self {
        let project = Self {
            folder: tempfile::tempdir().expect("project"),
        };
        for (relative, contents) in Self::FILES {
            project.write(relative, contents);
        }
        project
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.folder.path().join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, contents).expect("file");
    }

    fn findings(&self) -> Vec<MigrationFinding> {
        MigrationAnalysis::check(self.folder.path())
            .expect("check")
            .findings
    }
}

#[test]
fn no_finding_of_the_check_has_an_old_word_in_its_name() {
    let findings = ReportedProject::new().findings();
    let old: Vec<&str> = findings
        .iter()
        .map(|finding| finding.feature.as_str())
        .filter(|feature| {
            feature
                .split('.')
                .any(|part| ReportedProject::OLD_WORDS.contains(&part))
        })
        .collect();
    assert!(old.is_empty(), "{old:?}");
}

#[test]
fn the_check_and_the_fix_name_the_current_command() {
    let project = ReportedProject::new();
    let checked = MigrationAnalysis::check(project.folder.path())
        .expect("check")
        .to_text();
    let fixed = MigrationFix::plan(project.folder.path())
        .expect("plan")
        .to_text(false);
    for text in [checked, fixed] {
        assert!(!text.contains(ReportedProject::OLD_COMMAND), "{text}");
        assert!(text.contains("yckr --k serve"), "{text}");
    }
}
