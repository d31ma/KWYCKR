use kwyckr::Failure;
use kwyckr::KwyckrCode;
use yckr_cli::CliFailure;

pub struct RenderMode;

impl RenderMode {
    pub fn reject(explicit: Option<&str>) -> Result<(), Failure> {
        if explicit.is_some() {
            return Err(CliFailure::coded(
                KwyckrCode::from_number(1001),
                "--render-mode has been removed.",
                "Native targets always host the client-rendered bundle in the platform web view; use target-native page companions for platform behavior (ADR 0019).",
            ));
        }
        Ok(())
    }
}
