pub struct BackendStopLine;

impl BackendStopLine {
    pub const PREFIX: &'static str = "tachyon-backend-stopped";

    #[must_use]
    pub fn line() -> String {
        String::from(Self::PREFIX)
    }

    #[must_use]
    pub fn is(line: &[u8]) -> bool {
        line.trim_ascii() == Self::PREFIX.as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::BackendStopLine;

    #[test]
    fn the_stop_line_reads_as_itself_and_nothing_else_does() {
        assert!(BackendStopLine::is(BackendStopLine::line().as_bytes()));
        assert!(BackendStopLine::is(b"tachyon-backend-stopped\r\n"));
        assert!(!BackendStopLine::is(b"tachyon-backend-stopped 1"));
        assert!(!BackendStopLine::is(b"tachyon-backend-ready 8080"));
        assert!(!BackendStopLine::is(b""));
    }
}
