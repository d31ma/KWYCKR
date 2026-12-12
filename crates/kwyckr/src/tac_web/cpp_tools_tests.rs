use super::CppTools;
use crate::web_runtime::EmscriptenTool;
use yckr_source::tac_cpp::CppCompilers;
use yckr_source::toolchain::Toolchain;

struct CppDoctorRows;

impl CppDoctorRows {
    const EMSCRIPTEN_ROW: usize = 0;
    const TEST_COMPILER_ROW: usize = 1;

    fn row(index: usize) -> Toolchain {
        CppTools::toolchains().swap_remove(index)
    }

    fn commands() -> Vec<String> {
        CppTools::toolchains()
            .into_iter()
            .map(|row| row.command)
            .collect()
    }
}

#[test]
fn doctor_lists_emscripten_and_the_test_compiler_for_cpp_services() {
    assert_eq!(
        CppDoctorRows::commands(),
        [
            String::from(EmscriptenTool::EMCC),
            CppCompilers::test_compiler().to_string_lossy().into_owned()
        ]
    );
}

#[test]
fn doctor_needs_emscripten_for_cpp_services() {
    let row = CppDoctorRows::row(CppDoctorRows::EMSCRIPTEN_ROW);
    assert!(row.required, "{row:?}");
}

#[test]
fn doctor_reports_the_cpp_test_compiler_as_optional() {
    let row = CppDoctorRows::row(CppDoctorRows::TEST_COMPILER_ROW);
    assert!(!row.required, "{row:?}");
}

#[test]
fn doctor_names_the_pinned_emscripten_version_in_its_install_advice() {
    let row = CppDoctorRows::row(CppDoctorRows::EMSCRIPTEN_ROW);
    assert!(
        row.install.contains(CppCompilers::EMSCRIPTEN_VERSION),
        "{}",
        row.install
    );
}
