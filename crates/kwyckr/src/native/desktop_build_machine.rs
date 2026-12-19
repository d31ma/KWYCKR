use crate::Failure;
use crate::KwyckrCode;
use yckr_contracts::NativeTarget;
use yckr_core::failure::diagnostic;
use yckr_core::native_companion::native_target_directory;

pub(super) struct DesktopBuildMachine;

impl DesktopBuildMachine {
    const CODE: u16 = 1605;
    const WINDOWS: &'static str =
        "The Windows host requires a Windows build machine with MSVC and the WebView2 SDK.";
    const LINUX: &'static str =
        "The Linux host requires a Linux build machine with GTK4 and WebKitGTK.";

    pub(super) fn check(target: NativeTarget, package: bool, system: &str) -> Result<(), Failure> {
        let name = native_target_directory(target);
        Self::requirement(target)
            .filter(|_| package && name != system)
            .map_or(Ok(()), |message| Err(Self::failure(message, name)))
    }

    const fn requirement(target: NativeTarget) -> Option<&'static str> {
        match target {
            NativeTarget::Windows => Some(Self::WINDOWS),
            NativeTarget::Linux => Some(Self::LINUX),
            NativeTarget::Macos | NativeTarget::Ios | NativeTarget::Android => None,
        }
    }

    fn failure(message: &str, name: &str) -> Failure {
        Failure::one(diagnostic(
            KwyckrCode::from_number(Self::CODE),
            message,
            Some(format!(
                "Build the app on that system. `yckr --kw bundle --target {name} --native` writes its project here without compiling it."
            )),
            None,
        ))
    }
}
