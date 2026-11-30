use clap::Subcommand;
use dyckr::failure::Failure;

#[derive(Debug, Subcommand)]
pub enum CacheCommand {
    #[command(about = "Report where the cache lives and what it holds")]
    Status,
    #[command(about = "Remove the runtime and build caches")]
    Clean,
}

impl CacheCommand {
    pub fn run(command: Option<&Self>) -> Result<(), Failure> {
        if matches!(command, Some(Self::Clean)) {
            let removed = dyckr::cache::clean()?;
            println!(
                "Cleared Tachyon runtime and build caches under {}",
                removed.root.display()
            );
            return Ok(());
        }

        let status = dyckr::cache::status();
        println!(
            "Tachyon cache\n  Root: {}\n  Runtime entries: {}",
            status.root.display(),
            status.runtime_entries
        );
        for (folder, entries) in &status.build_entries {
            println!("  Build cache {folder}: {entries} entries");
        }
        Ok(())
    }
}
