use clap::ValueEnum;
use dyckr_cli::CliFailure;
use kwyckr::KwyckrCode;
use kwyckr::{AppTarget, Failure};
use yckr_contracts::NativeTarget;

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum BuildTarget {
    #[value(alias = "browser")]
    Web,
    #[value(aliases = ["mac", "darwin", "osx"])]
    Macos,
    Ios,
    Linux,
    #[value(aliases = ["win", "win32"])]
    Windows,
    Android,
    All,
}

impl BuildTarget {
    #[must_use]
    pub const fn app_target(self) -> Option<AppTarget> {
        match self {
            Self::All => None,
            Self::Web => Some(AppTarget::Web),
            Self::Macos => Some(AppTarget::Macos),
            Self::Ios => Some(AppTarget::Ios),
            Self::Linux => Some(AppTarget::Linux),
            Self::Windows => Some(AppTarget::Windows),
            Self::Android => Some(AppTarget::Android),
        }
    }

    #[must_use]
    pub const fn native(self) -> Option<NativeTarget> {
        match self {
            Self::Web | Self::All => None,
            Self::Macos => Some(NativeTarget::Macos),
            Self::Ios => Some(NativeTarget::Ios),
            Self::Linux => Some(NativeTarget::Linux),
            Self::Windows => Some(NativeTarget::Windows),
            Self::Android => Some(NativeTarget::Android),
        }
    }

    #[must_use]
    pub const fn directory(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Macos => "macos",
            Self::Ios => "ios",
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::Android => "android",
            Self::All => "all",
        }
    }

    pub fn parse(value: &str) -> Result<Self, Failure> {
        match value.to_ascii_lowercase().as_str() {
            "web" | "browser" => Ok(Self::Web),
            "macos" | "mac" | "darwin" | "osx" => Ok(Self::Macos),
            "ios" => Ok(Self::Ios),
            "linux" => Ok(Self::Linux),
            "windows" | "win" | "win32" => Ok(Self::Windows),
            "android" => Ok(Self::Android),
            "all" => Ok(Self::All),
            _ => Err(CliFailure::coded(
                KwyckrCode::from_number(1001),
                format!("Unknown bundle target '{value}'."),
                "Use web, macos, windows, linux, android, ios, or all.",
            )),
        }
    }
}
