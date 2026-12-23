use crate::compiler::portable_path;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) struct ComponentTree<'a> {
    pub(super) project_root: &'a Path,
    pub(super) root: &'a Path,
    pub(super) current_name: fn(&str) -> String,
}

impl ComponentTree<'_> {
    pub(super) fn relative(&self, path: &Path) -> String {
        portable_path(path.strip_prefix(self.project_root).unwrap_or(path))
    }
}
