use crate::ScanError;
use std::fs::{self, DirEntry};
use std::path::{Path, PathBuf};

pub struct FileTree;

impl FileTree {
    pub fn files(root: &Path) -> Result<Vec<PathBuf>, ScanError> {
        let mut files = Vec::new();
        Self::walk(root, &mut files)?;
        files.sort();
        Ok(files)
    }

    fn walk(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), ScanError> {
        for entry in fs::read_dir(folder).map_err(|error| ScanError::new(folder, &error))? {
            let entry = entry.map_err(|error| ScanError::new(folder, &error))?;
            Self::add_entry(&entry, files)?;
        }
        Ok(())
    }

    fn add_entry(entry: &DirEntry, files: &mut Vec<PathBuf>) -> Result<(), ScanError> {
        let path = entry.path();
        if Self::is_folder(entry, &path)? {
            return Self::walk(&path, files);
        }
        files.push(path);
        Ok(())
    }

    fn is_folder(entry: &DirEntry, path: &Path) -> Result<bool, ScanError> {
        let kind = entry
            .file_type()
            .map_err(|error| ScanError::new(path, &error))?;
        if kind.is_symlink() {
            return Ok(path.is_dir());
        }
        Ok(kind.is_dir())
    }
}
