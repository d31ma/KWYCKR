use kwyckr::method_coverage::RecordedCalls;
use std::path::Path;
use std::time::SystemTime;

pub struct OtherRealm {
    record: Option<RecordedCalls>,
}

impl OtherRealm {
    pub const NAME: &'static str = "server";
    pub const NOT_CURRENT: &'static str =
        "server coverage: not recorded or out of date. Run yckr --k test to record it.";

    #[must_use]
    pub fn read(project: &Path) -> Self {
        Self {
            record: Self::current_record(project),
        }
    }

    #[must_use]
    pub fn record(&self) -> Option<&RecordedCalls> {
        self.record.as_ref()
    }

    fn current_record(project: &Path) -> Option<RecordedCalls> {
        let recorded = Self::recorded_time(project)?;
        let newest = Self::newest_change(&project.join(Self::NAME));
        RecordedCalls::read(project)
            .filter(|calls| calls.realm_successful(Self::NAME))
            .filter(|_| newest.is_none_or(|changed| changed <= recorded))
    }

    fn recorded_time(project: &Path) -> Option<SystemTime> {
        std::fs::metadata(RecordedCalls::path(project))
            .and_then(|metadata| metadata.modified())
            .ok()
    }

    fn newest_change(folder: &Path) -> Option<SystemTime> {
        let mut newest = None;
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            newest = newest.max(Self::entry_change(&entry.path()));
        }
        newest
    }

    fn entry_change(path: &Path) -> Option<SystemTime> {
        if path.is_dir() {
            return Self::newest_change(path);
        }
        std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    }
}
