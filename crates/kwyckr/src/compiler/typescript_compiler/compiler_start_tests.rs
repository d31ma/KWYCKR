#![allow(clippy::expect_used)]

use super::TypeScriptCompiler;
use crate::Failure;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

struct CountedCompiler {
    project: tempfile::TempDir,
}

impl CountedCompiler {
    const SOURCE: &'static str = "client/services/ClockService.ts";
    const BYTES: &'static [u8] = b"export default class ClockService { ticks: number = 1 }\n";
    const OUTPUT: &'static str = "export default class ClockService { ticks = 1 }";
    const STARTS: &'static str = "starts.txt";
    const PROGRAM: &'static str = "node_modules/.bin/tsc";
    const EXECUTABLE: u32 = 0o755;

    fn new(version: &str, emit: &str) -> Self {
        let project = tempfile::tempdir().expect("project");
        let program = project.path().join(Self::PROGRAM);
        fs::create_dir_all(program.parent().expect("bin folder")).expect("bin folder");
        let starts = project.path().join(Self::STARTS);
        let script = format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\ncase \"$1\" in --version) echo 'Version {version}'; exit 0;; esac\n{emit}\n",
            starts.display()
        );
        fs::write(&program, script).expect("compiler");
        fs::set_permissions(&program, fs::Permissions::from_mode(Self::EXECUTABLE))
            .expect("compiler mode");
        Self { project }
    }

    fn source(&self) -> PathBuf {
        self.project.path().join(Self::SOURCE)
    }

    async fn transpile(&self) -> Result<Vec<u8>, Failure> {
        TypeScriptCompiler::transpile(
            self.project.path(),
            self.project.path(),
            &self.source(),
            Self::SOURCE,
            Self::BYTES,
        )
        .await
    }

    fn starts(&self) -> usize {
        fs::read_to_string(self.project.path().join(Self::STARTS))
            .expect("start list")
            .lines()
            .count()
    }
}

#[tokio::test]
async fn one_file_starts_the_compiler_once() {
    let emit = format!(
        "printf '%s' '{}' > \"$3/ClockService.js\"",
        CountedCompiler::OUTPUT
    );
    let compiler = CountedCompiler::new("7.0.2", &emit);

    let emitted = compiler.transpile().await.expect("compiled file");

    assert_eq!(emitted, CountedCompiler::OUTPUT.as_bytes());
    assert_eq!(compiler.starts(), 1);
}

#[tokio::test]
async fn an_old_compiler_is_still_reported_with_its_version() {
    let emit = "echo \"error TS5023: Unknown compiler option '--ignoreConfig'.\"; exit 1";
    let compiler = CountedCompiler::new("5.9.3", emit);

    let failure = compiler.transpile().await.expect_err("old compiler");
    let message = &failure.diagnostics()[0].message;

    assert!(
        message.contains("found TypeScript 'Version 5.9.3'"),
        "{message}"
    );
    assert!(
        message.contains("requires TypeScript 6 or newer"),
        "{message}"
    );
}

#[tokio::test]
async fn a_new_compiler_that_refuses_the_file_is_reported_with_its_own_text() {
    let emit = "echo 'ClockService.ts(1,8): error TS1005: expected.'; exit 1";
    let compiler = CountedCompiler::new("7.0.2", emit);

    let failure = compiler.transpile().await.expect_err("refused file");
    let message = &failure.diagnostics()[0].message;

    assert!(message.contains("error TS1005"), "{message}");
}
