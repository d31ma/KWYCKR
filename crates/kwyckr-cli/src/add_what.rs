use crate::add_options::AddOptions;
use clap::Subcommand;
use std::path::Path;

#[derive(Clone, Debug, Subcommand)]
pub enum AddWhat {
    #[command(
        about = "Add a client or server language with an example and its test, for example: yckr --kw add language client ts"
    )]
    Language {
        #[arg(help = "client or server")]
        realm: String,
        #[arg(
            help = "Language: js, ts, dart, rs, cs, fs, go, rb, lua, cpp, swift, kt, java, py for client; js, ts, py, go, java, groovy, kt, cs, fs, php, rb, lua, rs, dart, cpp for server"
        )]
        language: String,
        #[command(flatten)]
        options: AddOptions,
    },
    #[command(about = "Add a build target, for example: yckr --kw add target ios")]
    Target {
        #[arg(help = "Target: web, macos, windows, linux, ios, android")]
        target: String,
        #[command(flatten)]
        options: AddOptions,
    },
    #[command(about = "Add an example with its tests, for example: yckr --kw add feature sockets")]
    Feature {
        #[arg(help = "Example: storage, sockets, topics, streams, http-client, error-handlers")]
        feature: String,
        #[command(flatten)]
        options: AddOptions,
    },
}

impl AddWhat {
    #[must_use]
    pub fn project(&self) -> &Path {
        match self {
            Self::Language { options, .. }
            | Self::Target { options, .. }
            | Self::Feature { options, .. } => &options.project,
        }
    }
}
