use std::io::{self, Write};

pub struct TerminalText;

impl TerminalText {
    const LINE_END: char = '\n';

    pub fn error_line(text: &str) {
        Self::error_block(&Self::line(text));
    }

    pub fn error_block(text: &str) {
        let _written = Self::write(&mut io::stderr(), text);
    }

    pub fn write_line(target: &mut dyn Write, text: &str) -> io::Result<()> {
        Self::write(target, &Self::line(text))
    }

    pub fn write(target: &mut dyn Write, text: &str) -> io::Result<()> {
        target.write_all(text.as_bytes())?;
        target.flush()
    }

    fn line(text: &str) -> String {
        format!(
            "{}{}",
            text.trim_end_matches(Self::LINE_END),
            Self::LINE_END
        )
    }
}
