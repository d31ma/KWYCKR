use clap::Args;

#[derive(Args, Debug)]
pub struct TyBackendChild {
    #[arg(long, hide = true)]
    pub backend: bool,
    #[arg(long, hide = true, requires = "backend")]
    pub production: bool,
}
