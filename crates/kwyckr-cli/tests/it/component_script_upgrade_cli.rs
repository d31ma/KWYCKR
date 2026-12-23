use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct ScriptedSite {
    folder: tempfile::TempDir,
}

impl ScriptedSite {
    const REFUSED: &'static str = "KW1310";
    const FILES: [(&'static str, &'static str); 4] = [
        ("client/pages/tac.html", "<lamp-list />\n"),
        (
            "client/components/lamp/list/tac.html",
            "<loop :for=\"lamp of lamps\"><p :key=\"lamp.name\">{lamp.name}</p></loop>\n",
        ),
        ("client/components/lamp/list/tac.css", "p { margin: 0; }\n"),
        (
            "client/components/lamp/list/tac.js",
            "// @ts-check\nexport default class extends Tac {\n  lamps = [{ name: 'Desk' }, { name: 'Floor' }]\n}\n",
        ),
    ];

    fn new() -> Result<Self, Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        for (relative, contents) in Self::FILES {
            let path = folder.path().join(relative);
            fs::create_dir_all(path.parent().unwrap_or(folder.path()))?;
            fs::write(path, contents)?;
        }
        Ok(Self { folder })
    }

    fn root(&self) -> &Path {
        self.folder.path()
    }

    fn run(&self, arguments: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .args(arguments)
            .current_dir(self.root())
            .output()?)
    }

    fn text(output: &Output) -> String {
        let streams = [output.stdout.as_slice(), output.stderr.as_slice()];
        String::from_utf8_lossy(&streams.concat()).into_owned()
    }
}

#[test]
fn a_component_script_is_a_manual_step_and_the_bundle_does_not_refuse_it() -> TestResult {
    let site = ScriptedSite::new()?;
    let fixed = site.run(&["migrate", "fix", "--write"])?;
    let report = ScriptedSite::text(&fixed);
    assert!(fixed.status.success(), "{report}");
    assert!(
        report.contains("manual   client/components/lamp/list/tac.js"),
        "{report}"
    );
    assert!(report.contains("1 manual step(s)"), "{report}");
    let bundled = ScriptedSite::text(&site.run(&["bundle"])?);
    assert!(!bundled.contains(ScriptedSite::REFUSED), "{bundled}");
    Ok(())
}
