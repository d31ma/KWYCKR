use crate::environment_value::EnvironmentValue;
use dyckr_cli::shutdown::LongRunningCommand;

#[derive(Clone, Copy, Debug)]
pub struct ServingPolicy {
    pub watch: bool,
    pub build: bool,
    pub self_restart: bool,
    pub command: LongRunningCommand,
}

impl ServingPolicy {
    const NODE_ENVIRONMENT: &'static str = "NODE_ENV";
    const PRODUCTION: &'static str = "production";
    const SKIP_BUNDLE: &'static str = "YON_SKIP_BUNDLE";
    const ALLOW_UNTESTED: &'static str = "TAC_ALLOW_UNTESTED";
    const ALLOWED: &'static str = "1";

    #[must_use]
    pub fn serve(no_watch: bool, no_bundle: bool, no_self_restart: bool) -> Self {
        let production = Self::node_production();
        Self {
            watch: Self::enabled(no_watch, production),
            build: Self::enabled(no_bundle, Self::skipping_bundle(production)),
            self_restart: !no_self_restart,
            command: LongRunningCommand::Serve,
        }
    }

    #[must_use]
    pub const fn preview(self_restart: bool) -> Self {
        Self {
            watch: true,
            build: true,
            self_restart,
            command: LongRunningCommand::Preview,
        }
    }

    #[must_use]
    pub const fn start() -> Self {
        Self {
            watch: false,
            build: false,
            self_restart: false,
            command: LongRunningCommand::Start,
        }
    }

    #[must_use]
    pub fn node_production() -> bool {
        std::env::var(Self::NODE_ENVIRONMENT).is_ok_and(|value| value == Self::PRODUCTION)
    }

    #[must_use]
    pub const fn ready_label(command: LongRunningCommand) -> &'static str {
        Self::label(command)
    }

    #[must_use]
    pub fn needs_coverage(self) -> bool {
        Self::coverage_needed(self.command, Self::untested_allowed())
    }

    const fn label(command: LongRunningCommand) -> &'static str {
        match command {
            LongRunningCommand::Preview => "Tachyon preview ready",
            LongRunningCommand::Start => "Tachyon production server ready",
            _ => "Tachyon server ready",
        }
    }

    fn enabled(turned_off: bool, held_back: bool) -> bool {
        !(turned_off || held_back)
    }

    fn skipping_bundle(production: bool) -> bool {
        EnvironmentValue::truthy(Self::SKIP_BUNDLE) || production
    }

    fn untested_allowed() -> bool {
        std::env::var(Self::ALLOW_UNTESTED).is_ok_and(|value| value == Self::ALLOWED)
    }

    fn coverage_needed(command: LongRunningCommand, allowed: bool) -> bool {
        command == LongRunningCommand::Preview && !allowed
    }
}
