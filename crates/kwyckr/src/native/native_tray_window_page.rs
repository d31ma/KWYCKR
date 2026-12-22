use crate::Failure;
use yckr_core::native_route_index::NativeRouteIndex;
use yckr_core::native_tray::NativeTray;
use yckr_core::native_tray_window::NativeTrayWindow;

pub(super) struct NativeTrayWindowPage;

impl NativeTrayWindowPage {
    pub(super) fn check(
        trays: &[NativeTray],
        shared: Option<&NativeTrayWindow>,
        index: &NativeRouteIndex,
    ) -> Result<(), Failure> {
        trays
            .iter()
            .filter_map(NativeTray::own_window)
            .chain(shared)
            .try_for_each(|window| window.validate_for(index))
    }
}
