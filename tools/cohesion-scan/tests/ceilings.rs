use cohesion_scan::{Report, Scan};
use std::error::Error;
use std::path::{Path, PathBuf};

type TestResult = Result<(), Box<dyn Error>>;

struct Ceilings;

impl Ceilings {
    const TOTAL: &'static str = "BASELINE";
    const DUPLICATION: &'static str = "DUPLICATION_BASELINE";
    const STRUCTURE: &'static str = "STRUCTURE_BASELINE";
    const FILE_NAME: &'static str = "FILE_NAME_BASELINE";

    fn tool_folder() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn report() -> Result<Report, Box<dyn Error>> {
        Ok(Scan::repository(&Self::tool_folder().join("../.."))?)
    }

    fn counts(report: &Report) -> [(&'static str, usize, &'static str); 4] {
        [
            ("cohesion violations", report.total, Self::TOTAL),
            (
                "duplicated blocks",
                report.duplication_total,
                Self::DUPLICATION,
            ),
            (
                "structure violations",
                report.structure_total,
                Self::STRUCTURE,
            ),
            (
                "file name violations",
                report.file_name_total,
                Self::FILE_NAME,
            ),
        ]
    }

    fn ceiling(file: &str) -> Result<usize, Box<dyn Error>> {
        let path: &Path = &Self::tool_folder().join(file);
        Ok(std::fs::read_to_string(path)?.trim().parse()?)
    }
}

#[test]
fn every_count_of_one_scan_stays_at_or_below_its_ceiling() -> TestResult {
    let report = Ceilings::report()?;
    let mut over = Vec::new();
    for (name, count, file) in Ceilings::counts(&report) {
        let ceiling = Ceilings::ceiling(file)?;
        if count > ceiling {
            over.push(format!("{count} {name}, ceiling {ceiling}"));
        }
    }
    assert!(over.is_empty(), "{}", over.join("; "));
    Ok(())
}
