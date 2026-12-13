use super::terminal_text::TerminalText;
use std::io::{self, Write};

#[derive(Default)]
struct Recorder {
    writes: Vec<Vec<u8>>,
}

impl Write for Recorder {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes.push(bytes.to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_line_and_its_line_feed_go_out_in_one_write_call() -> io::Result<()> {
    let mut recorder = Recorder::default();
    TerminalText::write_line(&mut recorder, "Rebuilt 3 route(s)")?;
    assert_eq!(recorder.writes, vec![b"Rebuilt 3 route(s)\n".to_vec()]);
    Ok(())
}

#[test]
fn a_line_that_already_ends_with_a_line_feed_gets_no_second_one() -> io::Result<()> {
    let mut recorder = Recorder::default();
    TerminalText::write_line(&mut recorder, "error[KW1]: broken\n")?;
    assert_eq!(recorder.writes, vec![b"error[KW1]: broken\n".to_vec()]);
    Ok(())
}

#[test]
fn a_block_of_several_lines_goes_out_in_one_write_call() -> io::Result<()> {
    let mut recorder = Recorder::default();
    TerminalText::write(&mut recorder, "first\n  help: second\n")?;
    assert_eq!(recorder.writes, vec![b"first\n  help: second\n".to_vec()]);
    Ok(())
}

#[test]
fn an_empty_block_writes_no_bytes() -> io::Result<()> {
    let mut recorder = Recorder::default();
    TerminalText::write(&mut recorder, "")?;
    let written: usize = recorder.writes.iter().map(Vec::len).sum();
    assert_eq!(written, 0);
    Ok(())
}
