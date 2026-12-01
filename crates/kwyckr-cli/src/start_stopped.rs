use dyckr_cli::CliFailure;
use kwyckr::Failure;

pub struct StartStopped;

impl StartStopped {
    const CODE: u16 = 2116;
    const MESSAGE: &'static str = "Start-up was stopped by a stop signal.";
    const HELP: &'static str = "Start the command again when you want it to serve.";

    #[must_use]
    pub fn failure() -> Failure {
        CliFailure::create(Self::CODE, Self::MESSAGE, Self::HELP)
    }

    #[must_use]
    pub fn is(failure: &Failure) -> bool {
        failure
            .diagnostics()
            .iter()
            .map(|diagnostic| diagnostic.code.number())
            .eq([Self::CODE])
    }
}

#[cfg(test)]
mod tests {
    use super::StartStopped;

    #[test]
    fn only_a_lone_stop_reads_as_a_stop() {
        assert!(StartStopped::is(&StartStopped::failure()));
        let other = dyckr_cli::CliFailure::create(1302, "other", "help");
        assert!(!StartStopped::is(&other));
    }
}
