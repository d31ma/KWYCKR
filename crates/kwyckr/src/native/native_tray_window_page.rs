use crate::Failure;
use yckr_core::native_route_index::NativeRouteIndex;
use yckr_core::native_tray::NativeTray;

pub(super) struct NativeTrayWindowPage;

impl NativeTrayWindowPage {
    pub(super) fn check(trays: &[NativeTray], index: &NativeRouteIndex) -> Result<(), Failure> {
        trays
            .iter()
            .filter_map(|tray| tray.window.as_ref())
            .try_for_each(|window| window.validate_for(index))
    }
}
