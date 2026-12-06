use dyckr_cli::CliFailure;
use kwyckr::Failure;
use kwyckr::KwyckrCode;

pub struct StartStopped;

impl StartStopped {
    const CODE: u16 = 2116;
    const MESSAGE: &'static str = "Start-up was stopped by a stop signal.";
    const HELP: &'static str = "Start the command again when you want it to serve.";

    #[must_use]
    pub fn failure() -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::CODE),
            Self::MESSAGE,
            Self::HELP,
        )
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
    use kwyckr::KwyckrCode;

    #[test]
    fn only_a_lone_stop_reads_as_a_stop() {
        assert!(StartStopped::is(&StartStopped::failure()));
        let other = dyckr_cli::CliFailure::coded(KwyckrCode::from_number(1302), "other", "help");
        assert!(!StartStopped::is(&other));
    }
}
