use crate::build_target::BuildTarget;
use crate::command_host::CommandHost;
use kwyckr::Failure;
use kwyckr::KwyckrCode;
use yckr_cli::CliFailure;

pub struct TargetList;

impl TargetList {
    pub fn resolve(
        explicit: &[BuildTarget],
        default: Option<BuildTarget>,
    ) -> Result<Vec<BuildTarget>, Failure> {
        let requested = Self::requested(explicit, default);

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

    fn requested(explicit: &[BuildTarget], default: Option<BuildTarget>) -> Vec<BuildTarget> {
        if explicit.is_empty() {
            return default.into_iter().collect();
        }
        explicit.to_vec()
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
