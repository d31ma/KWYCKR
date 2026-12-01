use std::error::Error;
use std::process::Command;

struct HelpNames;

impl HelpNames {
    fn help(arguments: &[&str]) -> Result<String, Box<dyn Error>> {
        let output = Command::new(env!("CARGO_BIN_EXE_kwyckr"))
            .args(arguments)
            .output()?;
        Ok(String::from_utf8(output.stdout)?)
    }
}

#[test]
fn kwyckr_help_names_yckr_kw_and_the_two_command_flow() -> Result<(), Box<dyn Error>> {
    let root = HelpNames::help(&["--help"])?;
    let serve = HelpNames::help(&["serve", "--help"])?;
    let preview = HelpNames::help(&["preview", "--help"])?;
    let add = HelpNames::help(&["add", "--help"])?;
    let doctor = HelpNames::help(&["doctor", "--help"])?;
    assert!(
        root.contains("Usage: yckr --kw [OPTIONS] [COMMAND]"),
        "{root}"
    );
    assert!(serve.contains("Usage: yckr --kw serve"), "{serve}");
    assert!(
        serve.contains("  yckr --k serve <root>     the backend"),
        "{serve}"
    );
    assert!(
        serve.contains("  yckr --kw serve <root>    the frontend"),
        "{serve}"
    );
    assert!(
        serve.contains("Or run both with one command: yckr --kw --k serve <root>"),
        "{serve}"
    );
    assert!(preview.contains("yckr --kw --k serve <root>"), "{preview}");
    assert!(
        add.contains("for example: yckr --kw add language server py"),
        "{add}"
    );
    assert!(doctor.contains("checked by yckr --k doctor"), "{doctor}");
    Ok(())
}
