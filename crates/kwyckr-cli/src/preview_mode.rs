use crate::build_target::BuildTarget;
use tachyon_contracts::NativeTarget;

#[derive(Clone, Copy, Debug)]
pub enum PreviewMode {
    Check,
    Native(NativeTarget),
    Web,
    Static(BuildTarget),
}

impl PreviewMode {
    #[must_use]
    pub fn for_target(target: BuildTarget, static_only: bool) -> Self {
        Self::chosen(target, static_only)
    }

    fn chosen(target: BuildTarget, static_only: bool) -> Self {
        match (static_only, target.native()) {
            (false, Some(native)) => Self::Native(native),
            (false, None) if target == BuildTarget::Web => Self::Web,
            _ => Self::Static(target),
        }
    }
}
