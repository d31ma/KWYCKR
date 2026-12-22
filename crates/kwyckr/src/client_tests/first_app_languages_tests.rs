#![allow(clippy::expect_used)]

use crate::one_test_per_case::one_test_per_case;
use crate::program_probe::ProgramProbe;
use crate::published_files::PublishedFiles;
use crate::required_toolchain::RequiredToolchain;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct FirstAppLanguage {
    extension: &'static str,
    program: &'static str,
    flag: &'static str,
    cases: usize,
}

impl FirstAppLanguage {
    const VERSION_FLAG: &'static str = "--version";
    const NODE: &'static str = "node";
    const DOTNET: &'static str = "dotnet";
    const TWO_CASES: usize = 2;
    const THREE_CASES: usize = 3;
    const JAVASCRIPT: Self = Self::new("js", Self::NODE, Self::VERSION_FLAG, Self::TWO_CASES);
    const TYPESCRIPT: Self = Self::new("ts", Self::NODE, Self::VERSION_FLAG, Self::TWO_CASES);
    const PYTHON: Self = Self::new("py", "python3", Self::VERSION_FLAG, Self::TWO_CASES);
    const JAVA: Self = Self::new("java", "javac", Self::VERSION_FLAG, Self::TWO_CASES);
    const KOTLIN: Self = Self::new("kt", "kotlinc", "-version", Self::TWO_CASES);
    const CSHARP: Self = Self::new("cs", Self::DOTNET, Self::VERSION_FLAG, Self::THREE_CASES);
    const FSHARP: Self = Self::new("fs", Self::DOTNET, Self::VERSION_FLAG, Self::THREE_CASES);
    const RUST: Self = Self::new("rs", "rustc", Self::VERSION_FLAG, Self::TWO_CASES);
    const DART: Self = Self::new("dart", "dart", Self::VERSION_FLAG, Self::TWO_CASES);
    const GO: Self = Self::new("go", "go", "version", Self::TWO_CASES);
    const SWIFT: Self = Self::new("swift", "swiftc", Self::VERSION_FLAG, Self::TWO_CASES);
    const RUBY: Self = Self::new("rb", "ruby", Self::VERSION_FLAG, Self::TWO_CASES);
    const LUA: Self = Self::new("lua", "lua", "-v", Self::TWO_CASES);
    const ALL: [Self; 13] = [
        Self::JAVASCRIPT,
        Self::TYPESCRIPT,
        Self::PYTHON,
        Self::JAVA,
        Self::KOTLIN,
        Self::CSHARP,
        Self::FSHARP,
        Self::RUST,
        Self::DART,
        Self::GO,
        Self::SWIFT,
        Self::RUBY,
        Self::LUA,
    ];
    const UNIX_ONLY_IN_CI: [&'static str; 1] = ["swiftc"];
    const FIRST_APP: &'static str = "docs/first-app";
    const STEPS: [&'static str; 3] = ["add-a-service", "call-the-server", "add-tests"];
    const CLIENT_FOLDER: &'static str = "client/";
    const CLIENT_REALM: &'static str = "client";
    const VIEW_FILE: &'static str = "view.html";

    const fn new(
        extension: &'static str,
        program: &'static str,
        flag: &'static str,
        cases: usize,
    ) -> Self {
        Self {
            extension,
            program,
            flag,
            cases,
        }
    }

    fn available(self) -> bool {
        let found = ProgramProbe::answers(self.program, self.flag);
        if !found {
            eprintln!(
                "skipping .{}: {} is unavailable",
                self.extension, self.program
            );
        }
        self.required_in_ci(found)
    }

    fn required_in_ci(self, found: bool) -> bool {
        if !cfg!(unix) && Self::UNIX_ONLY_IN_CI.contains(&self.program) {
            return found;
        }
        RequiredToolchain::checked(self.program, found)
    }

    fn suffix(self) -> String {
        format!(".{}", self.extension)
    }

    fn own_code(self, found: &[(String, String)]) -> String {
        let suffix = self.suffix();
        found
            .iter()
            .filter(|(relative, _)| relative.ends_with(&suffix))
            .map(|(_, code)| code.as_str())
            .collect()
    }

    fn chosen(self, relative: &str, own_code: &str) -> bool {
        let realm_path = relative.trim_start_matches(Self::CLIENT_REALM);
        relative.ends_with(&self.suffix())
            || relative.ends_with(Self::VIEW_FILE)
            || own_code.contains(realm_path)
    }

    fn write_when_chosen(self, root: &Path, file: (&str, &str), own_code: &str) {
        let (relative, code) = file;
        if !self.chosen(relative, own_code) {
            return;
        }
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(path, code).expect("source");
    }

    fn write_step(self, root: &Path, step: &str) {
        let folder = PublishedFiles::folder(Self::FIRST_APP).join(step);
        let found = PublishedFiles::read(&folder, Self::CLIENT_FOLDER);
        let own_code = self.own_code(&found);
        for (relative, code) in &found {
            self.write_when_chosen(root, (relative.as_str(), code.as_str()), &own_code);
        }
    }

    fn write_steps(self, root: &Path) {
        for step in Self::STEPS {
            self.write_step(root, step);
        }
    }

    fn run_first_app_tabs(self) {
        if !self.available() {
            return;
        }
        let project = tempfile::tempdir().expect("project");
        self.write_steps(project.path());
        let unit = format!("client/tests/CounterServiceTest.{}", self.extension);
        let report = super::run(project.path(), Path::new(&unit))
            .unwrap_or_else(|failure| panic!("{}: {failure}", self.extension));
        assert!(report.failure.is_none(), "{}: {report:?}", self.extension);
        assert_eq!(
            report.cases.len(),
            self.cases,
            "{}: {report:?}",
            self.extension
        );
        let passed: Vec<bool> = report.cases.iter().map(|case| case.passed).collect();
        assert_eq!(
            passed,
            vec![true; self.cases],
            "{}: {report:?}",
            self.extension
        );
    }
}

fn build_and_test(language: FirstAppLanguage) {
    language.run_first_app_tabs();
}

one_test_per_case!(
    the_first_app_tabs,
    build_and_test,
    all FirstAppLanguage::ALL,
    [
        the_first_app_javascript_tabs_build_and_pass_their_tests => FirstAppLanguage::JAVASCRIPT,
        the_first_app_typescript_tabs_build_and_pass_their_tests => FirstAppLanguage::TYPESCRIPT,
        the_first_app_python_tabs_build_and_pass_their_tests => FirstAppLanguage::PYTHON,
        the_first_app_java_tabs_build_and_pass_their_tests => FirstAppLanguage::JAVA,
        the_first_app_kotlin_tabs_build_and_pass_their_tests => FirstAppLanguage::KOTLIN,
        the_first_app_csharp_tabs_build_and_pass_their_tests => FirstAppLanguage::CSHARP,
        the_first_app_fsharp_tabs_build_and_pass_their_tests => FirstAppLanguage::FSHARP,
        the_first_app_rust_tabs_build_and_pass_their_tests => FirstAppLanguage::RUST,
        the_first_app_dart_tabs_build_and_pass_their_tests => FirstAppLanguage::DART,
        the_first_app_go_tabs_build_and_pass_their_tests => FirstAppLanguage::GO,
        the_first_app_swift_tabs_build_and_pass_their_tests => FirstAppLanguage::SWIFT,
        the_first_app_ruby_tabs_build_and_pass_their_tests => FirstAppLanguage::RUBY,
        the_first_app_lua_tabs_build_and_pass_their_tests => FirstAppLanguage::LUA,
    ]
);
