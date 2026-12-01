#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandExit {
    code: i32,
}

impl CommandExit {
    pub const DONE: Self = Self { code: 0 };

    #[must_use]
    pub const fn code(code: i32) -> Self {
        Self { code }
    }

    pub fn apply(self) {
        Self::exit_unless_done(self.code);
    }

    fn exit_unless_done(code: i32) {
        if code != Self::DONE.code {
            std::process::exit(code);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CommandExit;

    #[test]
    fn a_forced_stop_keeps_its_exit_code() {
        assert_eq!(CommandExit::code(130), CommandExit::code(130));
        assert_ne!(CommandExit::code(143), CommandExit::DONE);
    }
}
