use tachyon_contracts::LauncherMessage;

#[derive(Debug)]
pub(crate) enum LinkStep {
    Reply(LauncherMessage),
    Quiet,
    InputClosed,
}
