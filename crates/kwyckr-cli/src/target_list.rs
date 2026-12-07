use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use dyckr_cli::CliFailure;
use kwyckr::Failure;
use kwyckr::KwyckrCode;

pub struct TargetList;

impl TargetList {
    pub fn resolve(
        explicit: &[BuildTarget],
        environment_names: &[&str],
        default: Option<BuildTarget>,
    ) -> Result<Vec<BuildTarget>, Failure> {
        let requested = if explicit.is_empty() {
            let environment = environment_names.iter().find_map(|name| {
                std::env::var(name)
                    .ok()
                    .filter(|value| !value.trim().is_empty())
            });
            if let Some(environment) = environment {
                Self::parse_list(&environment)?
            } else {
                default.into_iter().collect()
            }
        } else {
            explicit.to_vec()
        };

        let mut resolved = Vec::new();
        for target in requested {
            let expansion: &[BuildTarget] = if target == BuildTarget::All {
                &[
                    BuildTarget::Web,
                    BuildTarget::Macos,
                    BuildTarget::Windows,
                    BuildTarget::Linux,
                    BuildTarget::Android,
                    BuildTarget::Ios,
                ]
            } else {
                std::slice::from_ref(&target)
            };
            for expanded in expansion {
                if !resolved.contains(expanded) {
                    resolved.push(*expanded);
                }
            }
        }
        Ok(resolved)
    }

    pub fn parse_list(value: &str) -> Result<Vec<BuildTarget>, Failure> {
        value
            .split(|character: char| character == ',' || character.is_ascii_whitespace())
            .filter(|part| !part.is_empty())
            .map(BuildTarget::parse)
            .collect()
    }

    pub fn require_one(
        targets: &[BuildTarget],
        command: &str,
        host: &CommandHost,
    ) -> Result<BuildTarget, Failure> {
        if let [target] = targets {
            return Ok(*target);
        }
        Err(CliFailure::coded(
            KwyckrCode::from_number(1001),
            format!("The {command} command requires exactly one target."),
            format!(
                "Pass one target with `{} {command} --target <target>`.",
                host.name
            ),
        ))
    }

    pub fn require_one_native(
        targets: &[BuildTarget],
        command: &str,
        host: &CommandHost,
    ) -> Result<BuildTarget, Failure> {
        let target = Self::require_one(targets, command, host)?;
        if target.native().is_some() {
            return Ok(target);
        }
        Err(CliFailure::coded(
            KwyckrCode::from_number(1001),
            format!("The {command} command requires a native target."),
            "Use macos, windows, linux, android, or ios.",
        ))
    }
}
