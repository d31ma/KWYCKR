use crate::program_probe::ProgramProbe;
use crate::required_toolchain::RequiredToolchain;
use yckr_source::tac_cpp::CppCompilers;

pub(super) enum UnitTool {
    Program {
        name: &'static str,
        flag: &'static str,
    },
    CppTestCompiler,
}

impl UnitTool {
    const VERSION_FLAG: &'static str = "--version";
    const CPP_COMPILER_LABEL: &'static str = "the C++ test compiler";
    const NOT_INSTALLED_IN_WINDOWS_CI: &'static str = "swiftc";

    pub(super) fn available(&self) -> bool {
        match self {
            Self::Program { name, flag } => Self::program_available(name, flag),
            Self::CppTestCompiler => Self::cpp_compiler_available(),
        }
    }

    fn program_available(name: &str, flag: &str) -> bool {
        if cfg!(windows) && name == Self::NOT_INSTALLED_IN_WINDOWS_CI {
            return ProgramProbe::answers(name, flag);
        }
        RequiredToolchain::answers(name, flag)
    }

    fn cpp_compiler_available() -> bool {
        let found = ProgramProbe::answers(
            &CppCompilers::test_compiler().to_string_lossy(),
            Self::VERSION_FLAG,
        );
        RequiredToolchain::checked(Self::CPP_COMPILER_LABEL, found)
    }
}
