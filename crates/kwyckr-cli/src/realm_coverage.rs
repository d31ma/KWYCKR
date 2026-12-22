use crate::client_results::ClientResults;
use crate::other_realm::OtherRealm;
use kwyckr::Failure;
use kwyckr::method_coverage::{ClassCoverage, CoverageReport, CoverageText, RecordedCalls};
use std::path::Path;

pub struct RealmCoverage;

impl RealmCoverage {
    pub fn print(
        project: &Path,
        own_calls: &RecordedCalls,
        other: &OtherRealm,
        strict: bool,
    ) -> Result<bool, Failure> {
        let own = Self::realm_report(project, own_calls, ClientResults::REALM)?;
        let shown = Self::shown_other_classes(project, other)?;
        let untested = own.covered() < own.total();
        let mut report = own;
        report.classes.extend(shown);
        Self::show(&report, strict);
        Self::note_other(project, other);
        Ok([strict, untested] == [true, true])
    }

    fn realm_report(
        project: &Path,
        calls: &RecordedCalls,
        realm: &str,
    ) -> Result<CoverageReport, Failure> {
        let built = CoverageReport::build(project, calls.clone())?;
        let classes = built
            .classes
            .into_iter()
            .filter(|class| Self::in_realm(class, realm))
            .collect();
        Ok(CoverageReport { classes })
    }

    fn shown_other_classes(
        project: &Path,
        other: &OtherRealm,
    ) -> Result<Vec<ClassCoverage>, Failure> {
        let Some(record) = other.record() else {
            return Ok(Vec::new());
        };
        Ok(Self::realm_report(project, record, OtherRealm::NAME)?.classes)
    }

    fn in_realm(class: &ClassCoverage, realm: &str) -> bool {
        class.file.split('/').next() == Some(realm)
    }

    fn show(report: &CoverageReport, strict: bool) {
        if report.total() == 0 {
            return;
        }
        println!("{}", CoverageText::summary(report));
        Self::print_lines(&Self::lines(report, strict));
    }

    fn print_lines(lines: &[String]) {
        for line in lines {
            println!("{line}");
        }
    }

    fn lines(report: &CoverageReport, strict: bool) -> Vec<String> {
        if strict {
            return CoverageText::details(report);
        }
        CoverageText::missing(report)
    }

    fn note_other(project: &Path, other: &OtherRealm) {
        let missing = other.record().is_none();
        if [missing, Self::other_in_use(project)] == [true, true] {
            println!("{}", OtherRealm::NOT_CURRENT);
        }
    }

    fn other_in_use(project: &Path) -> bool {
        let units = kwyckr::client_tests::units(project, OtherRealm::NAME);
        let classes = Self::realm_report(project, &RecordedCalls::default(), OtherRealm::NAME)
            .map(|report| report.classes)
            .unwrap_or_default();
        [units.is_empty(), classes.is_empty()] != [true, true]
    }
}
