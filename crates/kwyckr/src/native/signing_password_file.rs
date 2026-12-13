use std::path::Path;

pub(super) struct SigningPasswordFile;

impl SigningPasswordFile {
    pub(super) fn check(key: &str, file: &Path, project: &Path) -> Result<(), String> {
        Self::require_file(key, file)?;
        Self::require_outside(key, file, project)
    }

    pub(super) fn read(key: &str, file: &Path, project: &Path) -> Result<String, String> {
        Self::check(key, file, project)?;
        let text = std::fs::read_to_string(file).map_err(|error| {
            format!(
                "{key} names '{}', which cannot be read: {error}",
                file.display()
            )
        })?;
        Ok(text.trim_end_matches(['\r', '\n']).to_owned())
    }

    fn require_file(key: &str, file: &Path) -> Result<(), String> {
        if file.is_file() {
            return Ok(());
        }
        Err(format!(
            "{key} names '{}', which is not a password file.",
            file.display()
        ))
    }

    fn require_outside(key: &str, file: &Path, project: &Path) -> Result<(), String> {
        let file = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
        let project = std::fs::canonicalize(project).unwrap_or_else(|_| project.to_path_buf());
        if !file.starts_with(&project) {
            return Ok(());
        }
        Err(format!(
            "{key} names a file inside the project folder. Keep the password file outside \
             the repository, so it is never committed."
        ))
    }
}
