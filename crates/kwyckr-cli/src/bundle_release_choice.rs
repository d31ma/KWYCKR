use crate::architecture_choice::ArchitectureChoice;
use clap::Args;

#[derive(Debug, Args)]
pub struct BundleReleaseChoice {
    #[arg(
        help = "Native app architecture: x64 or arm64 for Windows, macOS and Android, or universal for macOS and Android. Defaults to the build machine's architecture, and to universal (arm64-v8a and x86_64) for Android",
        long,
        value_enum
    )]
    pub arch: Option<ArchitectureChoice>,
    #[arg(
        help = "Build release packages. Android builds an APK and an AAB signed with the keystore in signing.android.keystore; macOS builds a Developer ID-signed, notarized .dmg for the team in native.apple.teamId; Linux builds an AppImage and a .deb; Windows builds an MSIX package signed with the certificate in signing.windows.certificate or signing.windows.thumbprint; iOS builds an .ipa for App Store Connect signed with the App Store profile in signing.ios.provisioningProfile",
        long
    )]
    pub release: bool,
    #[arg(
        help = "Build the iOS app for a physical iPhone or iPad instead of the simulator, signed with the development or ad hoc profile in signing.ios.provisioningProfile",
        long
    )]
    pub device: bool,
}
