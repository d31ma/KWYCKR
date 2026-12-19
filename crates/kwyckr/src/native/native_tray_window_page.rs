use crate::Failure;
use yckr_core::native_route_index::NativeRouteIndex;
use yckr_core::native_tray::NativeTray;

pub(super) struct NativeTrayWindowPage;

impl NativeTrayWindowPage {
    pub(super) fn check(
        tray: Option<&NativeTray>,
        index: &NativeRouteIndex,
    ) -> Result<(), Failure> {
        tray.and_then(|tray| tray.window.as_ref())
            .map_or(Ok(()), |window| window.validate_for(index))
    }
}
