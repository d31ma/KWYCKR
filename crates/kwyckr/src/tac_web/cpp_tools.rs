use crate::tac_cpp::CppCompilers;
use crate::web_runtime::EmscriptenTool;
use yckr_source::command_probe::CommandProbe;
use yckr_source::toolchain::Toolchain;

pub struct CppTools;

impl CppTools {
    const REQUIREMENT: &'static str = "C++ services on the web";
    const TEST_REQUIREMENT: &'static str = "C++ test units";
    const VERSION: [&'static str; 1] = ["--version"];
    const TEST_INSTALL: &'static str = "Install clang++ (Xcode Command Line Tools on macOS, the clang package on Linux, LLVM on Windows) or set toolchains.cpp.compiler in ~/.yckr/config.json to a C++20 compiler. `yckr --kw test` compiles C++ test units with it.";

    #[must_use]
    pub fn toolchains() -> Vec<Toolchain> {
        let emscripten = EmscriptenTool::new(String::from(CppCompilers::EMSCRIPTEN_VERSION));
        let test_compiler = Self::test_compiler();
        vec![
            Toolchain {
                requirement: String::from(Self::REQUIREMENT),
                command: String::from(EmscriptenTool::EMCC),
                state: emscripten.state(),
                install: emscripten.install(),
                required: true,
            },
            Toolchain {
                requirement: String::from(Self::TEST_REQUIREMENT),
                state: CommandProbe::version_state(&test_compiler, &Self::VERSION),
                command: test_compiler,
                install: String::from(Self::TEST_INSTALL),
                required: false,
            },
        ]
    }

    pub(crate) fn test_compiler() -> String {
        CppCompilers::test_compiler().to_string_lossy().into_owned()
    }
}
