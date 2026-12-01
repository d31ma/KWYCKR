#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandExit {
    code: i32,
    now: bool,
}

impl CommandExit {
    pub const DONE: Self = Self {
        code: 0,
        now: false,
    };
    pub const STOPPED: Self = Self { code: 0, now: true };

    #[must_use]
    pub const fn code(code: i32) -> Self {
        Self { code, now: true }
    }

    pub fn apply(self) {
        Self::exit_when(self.now, self.code);
    }

    fn exit_when(now: bool, code: i32) {
        if now {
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

    #[test]
    fn a_stop_ends_the_process_with_exit_code_zero_but_a_normal_end_does_not_exit_early() {
        assert_ne!(CommandExit::STOPPED, CommandExit::DONE);
        assert_eq!(CommandExit::STOPPED, CommandExit { code: 0, now: true });
        assert_eq!(
            CommandExit::DONE,
            CommandExit {
                code: 0,
                now: false
            }
        );
    }
}
