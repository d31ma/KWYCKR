use yckr_contracts::NativeTarget;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeToolkit {
    SwiftUi,
    WinUi,
    Gtk,
    Compose,
}

impl NativeToolkit {
    #[must_use]
    pub fn for_target(target: NativeTarget) -> Option<NativeToolkit> {
        match target {
            NativeTarget::Macos => Some(Self::SwiftUi),
            NativeTarget::Linux
            | NativeTarget::Windows
            | NativeTarget::Android
            | NativeTarget::Ios => None,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::SwiftUi => "SwiftUI",
            Self::WinUi => "WinUI",
            Self::Gtk => "GTK",
            Self::Compose => "Jetpack Compose",
        }
    }
}
