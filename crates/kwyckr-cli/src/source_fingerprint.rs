use std::hash::{Hash as _, Hasher as _};
use std::path::Path;

pub struct SourceFingerprint;

impl SourceFingerprint {
    #[must_use]
    pub fn of(project: &Path) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        let mut pending = vec![project.join("client"), project.join("server")];
        pending.push(project.join("package.json"));
        while let Some(current) = pending.pop() {
            let Ok(metadata) = std::fs::symlink_metadata(&current) else {
                continue;
            };
            if metadata.is_dir() {
                let Ok(entries) = std::fs::read_dir(&current) else {
                    continue;
                };
                let mut children: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
                children.sort();
                pending.extend(children);
                continue;
            }
            current.hash(&mut hasher);
            metadata.len().hash(&mut hasher);
            if let Ok(modified) = metadata.modified()
                && let Ok(elapsed) = modified.duration_since(std::time::UNIX_EPOCH)
            {
                elapsed.as_nanos().hash(&mut hasher);
            }
        }
        hasher.finish()
    }
}
