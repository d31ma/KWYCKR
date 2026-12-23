use super::fix::MigrationFix;
use super::{MigrationFinding, MigrationStatus};
use std::path::Path;
use yckr_core::page_file_name::PageFileName;

pub(super) struct OldPageName;

impl OldPageName {
    pub(super) const FOLDERS: [&'static str; 2] = ["client/pages", "client/components"];
    const FEATURE: &'static str = "page.old_name";
    const OLD_STEM: &'static str = "tac";
    const CURRENT_STEM: &'static str = "view";
    const VIEW_EXTENSIONS: [&'static str; 2] = ["html", "css"];

    pub(super) fn current(relative: &str) -> Option<String> {
        let (folder, name) = relative.rsplit_once('/')?;
        let extension = PageFileName::extension(name)?;
        let renamed = [Self::is_page_folder(folder), Self::is_page_file(extension)] == [true, true];
        let current = PageFileName::new_name(name).filter(|_| renamed)?;
        Some(format!("{folder}/{current}"))
    }

    pub(super) fn on_disk(root: &Path, folder: &str, extension: &str) -> String {
        let current = format!("{folder}/{}.{extension}", Self::CURRENT_STEM);
        let old = format!("{folder}/{}.{extension}", Self::OLD_STEM);
        let only_old = [root.join(&current).exists(), root.join(&old).exists()] == [false, true];
        [current, old][usize::from(only_old)].clone()
    }

    pub(super) fn is_duplicate(root: &Path, relative: &str) -> bool {
        Self::current(relative).is_some_and(|current| root.join(current).exists())
    }

    pub(super) fn finding(relative: &str) -> Option<MigrationFinding> {
        let extension = relative.rsplit_once('.').map(|(_, extension)| extension)?;
        Self::is_view_file(extension).then_some(())?;
        let current = Self::current(relative)?;
        Some(MigrationFinding::new(
            relative,
            Self::FEATURE,
            MigrationStatus::Changed,
            "Page and component files are named view.html and view.css; this file has the name of an older release.",
            Some(&format!(
                "Run 'yckr --kw migrate fix --write' to rename it to {current}."
            )),
        ))
    }

    fn is_page_folder(folder: &str) -> bool {
        Self::FOLDERS
            .iter()
            .filter_map(|root| folder.strip_prefix(root))
            .any(|rest| [rest.is_empty(), rest.starts_with('/')].contains(&true))
    }

    fn is_page_file(extension: &str) -> bool {
        [
            Self::is_view_file(extension),
            MigrationFix::LANGUAGES.contains(&extension),
        ]
        .contains(&true)
    }

    fn is_view_file(extension: &str) -> bool {
        Self::VIEW_EXTENSIONS.contains(&extension)
    }
}
