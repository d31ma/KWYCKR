pub struct BackendReady;

impl BackendReady {
    pub const PREFIX: &'static str = "tachyon-backend-ready ";

    #[must_use]
    pub fn line(port: u16) -> String {
        format!("{}{port}", Self::PREFIX)
    }

    #[must_use]
    pub fn port(line: &[u8]) -> Option<u16> {
        let text = std::str::from_utf8(line).ok()?;
        let number = text.trim_end().strip_prefix(Self::PREFIX)?;
        number.parse::<u16>().ok().filter(|port| *port != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::BackendReady;

    #[test]
    fn the_ready_line_carries_the_port_and_nothing_else_reads_as_one() {
        assert_eq!(BackendReady::line(4321), "tachyon-backend-ready 4321");
        assert_eq!(
            BackendReady::port(b"tachyon-backend-ready 4321\n"),
            Some(4321)
        );
        assert_eq!(BackendReady::port(b"tachyon-backend-ready 0\n"), None);
        assert_eq!(BackendReady::port(b"tachyon-backend-ready soon\n"), None);
        assert_eq!(
            BackendReady::port(b"Tachyon server ready at http://127.0.0.1:8080/\n"),
            None
        );
    }
}
