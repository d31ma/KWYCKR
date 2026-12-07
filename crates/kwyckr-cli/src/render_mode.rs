use dyckr_cli::CliFailure;
use kwyckr::Failure;
use kwyckr::KwyckrCode;

pub struct RenderMode;

impl RenderMode {
    pub fn reject(explicit: Option<&str>) -> Result<(), Failure> {
        if explicit.is_some()
            || std::env::var("TAC_RENDER_MODE").is_ok_and(|value| !value.trim().is_empty())
        {
            return Err(CliFailure::coded(
                KwyckrCode::from_number(1001),
                "--render-mode and TAC_RENDER_MODE have been removed.",
                "Native targets always host the client-rendered bundle in the platform web view; use target-native page companions for platform behavior (ADR 0019).",
            ));
        }
        Ok(())
    }
}
