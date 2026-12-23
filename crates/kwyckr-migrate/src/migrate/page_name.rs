use crate::project::{CompanionKind, companion_kind};

pub(super) struct PageName;

impl PageName {
    pub(super) const OLD_STEM: &'static str = "tac";
    pub(super) const CURRENT_STEM: &'static str = "view";
    const STEMS: [&'static str; 2] = [Self::CURRENT_STEM, Self::OLD_STEM];
    pub(super) const VIEW_EXTENSION: &'static str = "html";

    pub(super) fn extension(name: &str) -> Option<&str> {
        let (stem, extension) = name.split_once('.')?;
        Self::STEMS.contains(&stem).then_some(extension)
    }

    pub(super) fn is_view(name: &str) -> bool {
        Self::extension(name) == Some(Self::VIEW_EXTENSION)
    }

    pub(super) fn renamed(name: &str) -> Option<String> {
        let (stem, extension) = name.split_once('.')?;
        (stem == Self::OLD_STEM).then(|| format!("{}.{extension}", Self::CURRENT_STEM))
    }

    pub(super) fn current(name: &str) -> String {
        Self::renamed(name).unwrap_or_else(|| String::from(name))
    }

    pub(super) fn companion_kind(name: &str) -> Option<CompanionKind> {
        companion_kind(&Self::current(name))
    }
}
