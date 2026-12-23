use super::super::old_page_name::OldPageName;
use super::super::{portable_path, sorted_entries};
use super::renames::FileMove;
use super::{ManualStep, MigrationFix};
use crate::Failure;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct PageNames {
    pub(super) moves: Vec<FileMove>,
    pub(super) manual_steps: Vec<ManualStep>,
}

impl PageNames {
    pub(super) fn plan(root: &Path, taken: &[String]) -> Result<Self, Failure> {
        let mut names = Self::default();
        Self::old_files(root)?
            .into_iter()
            .filter(|file_move| !taken.contains(&file_move.from))
            .for_each(|file_move| names.add(root, file_move));
        Ok(names)
    }

    pub(super) fn is_allowed_move(from: &str, to: &str) -> bool {
        OldPageName::current(from).as_deref() == Some(to)
    }

    pub(super) fn follow(&self, step: &mut ManualStep) {
        let renamed = self.moves.iter().find(|moved| moved.from == step.source);
        if let Some(moved) = renamed {
            step.source.clone_from(&moved.to);
        }
    }

    fn add(&mut self, root: &Path, file_move: FileMove) {
        let step = Self::two_names_step(root, &file_move);
        self.moves.extend(step.is_none().then_some(file_move));
        self.manual_steps.extend(step);
    }

    fn old_files(root: &Path) -> Result<Vec<FileMove>, Failure> {
        let mut files = Vec::new();
        let mut pending: Vec<PathBuf> = OldPageName::FOLDERS
            .iter()
            .map(|folder| root.join(folder))
            .filter(|folder| MigrationFix::is_real_directory(folder))
            .collect();
        while let Some(folder) = pending.pop() {
            Self::read_folder(root, &folder, &mut pending, &mut files)?;
        }
        files.sort_by(|left, right| left.from.cmp(&right.from));
        Ok(files)
    }

    fn read_folder(
        root: &Path,
        folder: &Path,
        pending: &mut Vec<PathBuf>,
        files: &mut Vec<FileMove>,
    ) -> Result<(), Failure> {
        for entry in sorted_entries(folder)? {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            files.extend(Self::old_file(root, &path)?);
            pending.extend(MigrationFix::walks_into(&path, &name)?.then_some(path));
        }
        Ok(())
    }

    fn old_file(root: &Path, path: &Path) -> Result<Option<FileMove>, Failure> {
        let metadata = MigrationFix::metadata(path)?;
        let regular = [metadata.is_file(), metadata.is_symlink()] == [true, false];
        let from = portable_path(path.strip_prefix(root).unwrap_or(path));
        let current = OldPageName::current(&from).filter(|_| regular);
        Ok(current.map(|to| FileMove { from, to }))
    }

    fn two_names_step(root: &Path, file_move: &FileMove) -> Option<ManualStep> {
        let FileMove { from, to } = file_move;
        root.join(to).exists().then(|| {
            ManualStep::new(
                from,
                format!("'{from}' and '{to}' are the same file under two names."),
                format!("Keep '{to}' and delete '{from}'."),
            )
        })
    }
}
