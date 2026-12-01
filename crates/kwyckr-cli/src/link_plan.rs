use crate::backend_choice::BackendChoice;
use crate::launcher_link::LauncherLink;

pub struct LinkPlan {
    pub choice: BackendChoice,
    pub launcher: LauncherLink,
}
