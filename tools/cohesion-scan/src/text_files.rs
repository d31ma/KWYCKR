use crate::ScanError;
use std::fs;
use std::panic;
use std::path::{Path, PathBuf};
use std::thread::{self, ScopedJoinHandle};

type Texts = Result<Vec<String>, ScanError>;
type ReadOne = fn(&Path) -> Result<String, ScanError>;

pub struct TextFiles;

impl TextFiles {
    const READERS: usize = 16;

    pub fn read(paths: &[PathBuf]) -> Texts {
        Self::read_with(paths, Self::strict)
    }

    pub fn read_lossy(paths: &[PathBuf]) -> Texts {
        Self::read_with(paths, Self::lossy)
    }

    fn read_with(paths: &[PathBuf], read_one: ReadOne) -> Texts {
        let share = paths.len().div_ceil(Self::READERS).max(1);
        thread::scope(|scope| {
            let readers: Vec<ScopedJoinHandle<'_, Texts>> = paths
                .chunks(share)
                .map(|part| scope.spawn(move || Self::read_part(part, read_one)))
                .collect();
            Self::joined(readers)
        })
    }

    fn joined(readers: Vec<ScopedJoinHandle<'_, Texts>>) -> Texts {
        let mut texts = Vec::new();
        for reader in readers {
            texts.extend(Self::answer(reader)?);
        }
        Ok(texts)
    }

    fn answer(reader: ScopedJoinHandle<'_, Texts>) -> Texts {
        reader
            .join()
            .unwrap_or_else(|reason| panic::resume_unwind(reason))
    }

    fn read_part(paths: &[PathBuf], read_one: ReadOne) -> Texts {
        paths.iter().map(|path| read_one(path)).collect()
    }

    fn strict(path: &Path) -> Result<String, ScanError> {
        fs::read_to_string(path).map_err(|error| ScanError::new(path, &error))
    }

    fn lossy(path: &Path) -> Result<String, ScanError> {
        let bytes = fs::read(path).map_err(|error| ScanError::new(path, &error))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
