use crate::coverage_check::CoverageCheck;
use yckr_cli::shutdown::LongRunningCommand;

#[derive(Clone, Copy, Debug)]
pub struct ServingPolicy {
    pub watch: bool,
    pub build: bool,
    pub self_restart: bool,
    pub coverage: CoverageCheck,
    pub command: LongRunningCommand,
}

impl ServingPolicy {
    const NODE_ENVIRONMENT: &'static str = "NODE_ENV";
    const PRODUCTION: &'static str = "production";

    #[must_use]
    pub fn serve(no_watch: bool, no_bundle: bool, no_self_restart: bool) -> Self {
        let production = Self::node_production();
        Self {
            watch: Self::enabled(no_watch, production),
            build: Self::enabled(no_bundle, production),
            self_restart: !no_self_restart,
            coverage: CoverageCheck::Required,
            command: LongRunningCommand::Serve,
        }
    }

    #[must_use]
    pub const fn preview(self_restart: bool, allow_untested: bool) -> Self {
        Self {
            watch: true,
            build: true,
            self_restart,
            coverage: CoverageCheck::chosen(allow_untested),
            command: LongRunningCommand::Preview,
        }
    }

    #[must_use]
    pub const fn start() -> Self {
        Self {
            watch: false,
            build: false,
            self_restart: false,
            coverage: CoverageCheck::Required,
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
        Self::coverage_needed(self.command, self.coverage)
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

    fn coverage_needed(command: LongRunningCommand, coverage: CoverageCheck) -> bool {
        command == LongRunningCommand::Preview && coverage == CoverageCheck::Required
    }
}
