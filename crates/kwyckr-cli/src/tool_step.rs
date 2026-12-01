use crate::command_host::CommandHost;
use kwyckr::tool_setup::{
    Consent, InstallContext, InstallRecipes, NeededTool, SystemRunner, ToolCheck, ToolSetup,
};
use kwyckr::{Failure, ProjectChoices};
use std::io::IsTerminal;
use std::path::Path;

pub struct ToolStep<'a> {
    pub host: &'a CommandHost,
}

impl ToolStep<'_> {
    pub fn run(
        &self,
        root: &Path,
        choices: &ProjectChoices,
        skip: bool,
        consent: Consent,
    ) -> Result<(), Failure> {
        self.run_unless_skipped(root, choices, skip, consent)
    }

    pub fn install_for_project(&self, root: &Path, answer_yes: bool) -> Result<(), Failure> {
        println!("Checking the tools that this project needs...");
        let toolchains = (self.host.toolchains)(root)?;
        let missing = ToolCheck::missing_for_project(&toolchains);
        let consent = Consent::from_options(answer_yes, std::io::stdin().is_terminal());
        Self::setup(root, &missing, consent)
    }

    pub fn print_notes(choices: &ProjectChoices) {
        let notes: Vec<&str> = choices
            .tac
            .iter()
            .map(|language| language.note())
            .filter(|note| !note.is_empty())
            .collect();
        println!("{}", notes.join("\n"));
    }

    fn run_unless_skipped(
        &self,
        root: &Path,
        choices: &ProjectChoices,
        skip: bool,
        consent: Consent,
    ) -> Result<(), Failure> {
        if skip {
            return Ok(());
        }
        self.check(root, choices, consent)
    }

    fn check(
        &self,
        root: &Path,
        choices: &ProjectChoices,
        consent: Consent,
    ) -> Result<(), Failure> {
        println!("\nChecking the tools that this app needs...");
        let toolchains = (self.host.toolchains)(root)?;
        let missing = ToolCheck::missing(&toolchains, choices);
        Self::setup(root, &missing, consent)
    }

    fn setup(root: &Path, missing: &[NeededTool], consent: Consent) -> Result<(), Failure> {
        if missing.is_empty() {
            println!("Every tool that this app needs is ready.");
            return Ok(());
        }
        Self::install(root, missing, consent)
    }

    fn install(root: &Path, missing: &[NeededTool], consent: Consent) -> Result<(), Failure> {
        let context = InstallContext::for_project(root)?;
        let plans = InstallRecipes::plans(missing, &context);
        let stdin = std::io::stdin();
        let mut input = stdin.lock();
        let mut output = std::io::stdout();
        let mut runner = SystemRunner;
        ToolSetup::new(&mut input, &mut output, &mut runner, consent).run(&plans)?;
        Ok(())
    }
}
