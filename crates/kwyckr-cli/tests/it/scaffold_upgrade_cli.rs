use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

struct OldScaffold {
    _folder: tempfile::TempDir,
    root: PathBuf,
}

impl OldScaffold {
    const FIXTURE: &'static str = "tests/fixtures/scaffold-26.36.01";
    const MIGRATE: &'static str = "migrate";
    const CHECK: &'static str = "check";
    const FIX: &'static str = "fix";
    const WRITE: &'static str = "--write";
    const BUNDLE: &'static str = "bundle";
    const PAGE: &'static str = "client/pages/tac.html";
    const ROUTES: &'static str = "server/routes";
    const ENV_EXAMPLE: &'static str = ".env.example";
    const ENV: &'static str = ".env";
    const PUBLISHED: &'static str = "dist/web/index.html";
    const MIGRATED_PAGE: &'static str = "<page-home />\n";
    const OLD_FORMS: [&'static str; 4] = [
        "view.page_markup",
        "companion.page",
        "environment.env_name",
        "server/routes/yon.js",
    ];
    const CHECK_NAMES: [&'static str; 7] = [
        "view.page_markup",
        "client/pages/tac.html",
        "companion.page",
        "client/pages/tac.js",
        "environment.env_name",
        ".env.example:1",
        "server/routes/yon.js",
    ];
    const FIX_MOVES: [&'static str; 3] = [
        "moved    server/routes/yon.js -> server/controllers/HomeController.js",
        "moved    client/pages/tac.js -> client/shared/scripts/home-page.js",
        "moved    client/pages/tac.css -> client/shared/styles/home-page.css",
    ];
    const PAGE_LINKS: [&'static str; 3] = [
        "/shared/styles/home-page.css",
        "/shared/scripts/home-page.js",
        "page-home",
    ];

    fn copied() -> Result<Self, Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        let root = folder.path().join("app");
        Self::copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join(Self::FIXTURE),
            &root,
        )?;
        Ok(Self {
            _folder: folder,
            root,
        })
    }

    fn copy_tree(from: &Path, to: &Path) -> TestResult {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            Self::copy_entry(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    }

    fn copy_entry(from: &Path, to: &Path) -> TestResult {
        if from.is_dir() {
            return Self::copy_tree(from, to);
        }
        fs::copy(from, to)?;
        Ok(())
    }

    fn run(&self, arguments: &[&str], extra: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .args(arguments)
            .arg(&self.root)
            .args(extra)
            .output()?)
    }

    fn check(&self) -> Result<(bool, String), Box<dyn Error>> {
        let output = self.run(&[Self::MIGRATE, Self::CHECK], &[])?;
        Ok((output.status.success(), Self::text(&output)))
    }

    fn fix(&self) -> Result<(bool, String), Box<dyn Error>> {
        let output = self.run(&[Self::MIGRATE, Self::FIX], &[Self::WRITE])?;
        Ok((output.status.success(), Self::text(&output)))
    }

    fn bundle(&self) -> Result<(bool, String), Box<dyn Error>> {
        let output = self.run(&[Self::BUNDLE], &[])?;
        Ok((output.status.success(), Self::text(&output)))
    }

    fn fixed(&self) -> Result<String, Box<dyn Error>> {
        let (fixed, report) = self.fix()?;
        assert!(fixed, "{report}");
        Ok(report)
    }

    fn text(output: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    }

    fn missing<'a>(text: &str, expected: &[&'a str]) -> Vec<&'a str> {
        expected
            .iter()
            .copied()
            .filter(|wanted| !text.contains(wanted))
            .collect()
    }

    fn still_shown<'a>(text: &str, gone: &[&'a str]) -> Vec<&'a str> {
        gone.iter()
            .copied()
            .filter(|old| text.contains(old))
            .collect()
    }
}

#[test]
fn migrate_check_names_every_old_form_of_the_26_36_01_scaffold() -> TestResult {
    let scaffold = OldScaffold::copied()?;
    let (checked, report) = scaffold.check()?;
    assert!(checked, "{report}");
    assert!(
        OldScaffold::missing(&report, &OldScaffold::CHECK_NAMES).is_empty(),
        "{report}"
    );
    Ok(())
}

#[test]
fn the_26_36_01_scaffold_does_not_bundle_before_the_fix() -> TestResult {
    let scaffold = OldScaffold::copied()?;
    let (bundled, report) = scaffold.bundle()?;
    assert!(!bundled, "{report}");
    Ok(())
}

#[test]
fn migrate_fix_moves_the_old_route_and_page_files() -> TestResult {
    let scaffold = OldScaffold::copied()?;
    let report = scaffold.fixed()?;
    let page = fs::read_to_string(scaffold.root.join(OldScaffold::PAGE))?;
    assert!(
        OldScaffold::missing(&report, &OldScaffold::FIX_MOVES).is_empty(),
        "{report}"
    );
    assert!(
        !scaffold.root.join(OldScaffold::ROUTES).exists(),
        "{report}"
    );
    assert_eq!(page, OldScaffold::MIGRATED_PAGE);
    Ok(())
}

#[test]
fn a_second_migrate_check_finds_no_old_form_after_the_fix() -> TestResult {
    let scaffold = OldScaffold::copied()?;
    let _report = scaffold.fixed()?;
    let (checked, rechecked) = scaffold.check()?;
    assert!(checked, "{rechecked}");
    assert!(
        OldScaffold::still_shown(&rechecked, &OldScaffold::OLD_FORMS).is_empty(),
        "{rechecked}"
    );
    Ok(())
}

#[test]
fn the_fixed_scaffold_bundles_a_page_that_links_its_moved_files() -> TestResult {
    let scaffold = OldScaffold::copied()?;
    let _report = scaffold.fixed()?;
    fs::copy(
        scaffold.root.join(OldScaffold::ENV_EXAMPLE),
        scaffold.root.join(OldScaffold::ENV),
    )?;
    let (bundled, report) = scaffold.bundle()?;
    assert!(bundled, "{report}");
    let page = fs::read_to_string(scaffold.root.join(OldScaffold::PUBLISHED))?;
    assert!(
        OldScaffold::missing(&page, &OldScaffold::PAGE_LINKS).is_empty(),
        "{page}"
    );
    Ok(())
}
