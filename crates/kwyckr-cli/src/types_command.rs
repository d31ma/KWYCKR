use kwyckr::{ComposedTypes, Failure};
use std::path::Path;

pub struct TypesCommand;

impl TypesCommand {
    pub fn execute(project: &Path) -> Result<(), Failure> {
        ComposedTypes::write(project)?;
        println!(
            "Wrote .tachyon/types/client/composed.d.ts and .tachyon/types/server/composed.d.ts in {}",
            project.display()
        );
        Ok(())
    }
}
