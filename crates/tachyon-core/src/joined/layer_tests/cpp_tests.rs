#![allow(clippy::expect_used)]

use std::path::Path;

#[test]
fn a_cpp_test_unit_runs_its_cases_with_the_native_compiler() {
    if std::process::Command::new(crate::tac_cpp::CppCompilers::test_compiler())
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("skipping: no C++ test compiler");
        return;
    }
    let root = tempfile::tempdir().expect("project");
    let files = [
        (
            "client/models/Order.hpp",
            "#pragma once\n#include <string>\n\nstruct Order {\n    std::string status;\n    int total = 0;\n};\n",
        ),
        (
            "client/services/BasketService.hpp",
            "#pragma once\n#include \"../models/Order.hpp\"\n\nclass [[Service]] BasketService {\npublic:\n    int count = 0;\n    void add(int amount) { count += amount; }\n};\n",
        ),
        (
            "client/tests/BasketTestSetup.hpp",
            "class [[TestSetup]] BasketTestSetup {};\n",
        ),
        (
            "client/tests/BasketServiceTest.hpp",
            "class [[Test(BasketTestSetup)]] BasketServiceTest {\npublic:\n    void testAdds() {\n        BasketService basket;\n        basket.add(2);\n        Assert::equals(2, basket.count);\n    }\n    void testFails() {\n        Assert::equals(3, 2, \"the total\");\n    }\n    void testReadsAnOrder() {\n        Order order = tachyon::json::JsonSerializer::deserialize<Order>(R\"({\"total\":4})\");\n        Assert::equals(4, order.total);\n    }\n};\n",
        ),
    ];
    for (relative, source) in files {
        let path = root.path().join(relative);
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        std::fs::write(path, source).expect("file");
    }
    let report =
        crate::client_tests::run(root.path(), Path::new("client/tests/BasketServiceTest.hpp"))
            .expect("report");
    let results: Vec<(String, bool)> = report
        .cases
        .iter()
        .map(|case| (case.name.clone(), case.passed))
        .collect();
    assert_eq!(
        results,
        [
            (String::from("testAdds"), true),
            (String::from("testFails"), false),
            (String::from("testReadsAnOrder"), true),
        ]
    );
    assert_eq!(
        report.cases[1].error.as_deref(),
        Some("the total ==> expected: <3> but was: <2>")
    );
}

#[test]
fn a_cpp_test_unit_names_its_setup() {
    let root = tempfile::tempdir().expect("project");
    let path = root.path().join("client/tests/BasketServiceTest.hpp");
    std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    std::fs::write(&path, "class [[Test(BasketTestSetup)]] BasketServiceTest {\npublic:\n    void testAdds() {}\n};\n").expect("file");
    let refused =
        crate::client_tests::run(root.path(), Path::new("client/tests/BasketServiceTest.hpp"))
            .expect_err("no setup");
    assert!(
        refused.to_string().contains("[[TestSetup]] TallyTestSetup"),
        "{refused}"
    );
}

#[test]
fn doctor_lists_emscripten_and_the_test_compiler_for_cpp_services() {
    let rows = kwyckr::test_support::tac_web::CppTools::toolchains();
    let commands: Vec<&str> = rows.iter().map(|row| row.command.as_str()).collect();
    assert_eq!(
        commands,
        [
            kwyckr::test_support::web_runtime::EmscriptenTool::EMCC,
            crate::tac_cpp::CppCompilers::test_compiler()
                .to_string_lossy()
                .as_ref()
        ]
    );
    assert!(rows[0].required && !rows[1].required);
    assert!(
        rows[0]
            .install
            .contains(crate::tac_cpp::CppCompilers::EMSCRIPTEN_VERSION),
        "{}",
        rows[0].install
    );
}
