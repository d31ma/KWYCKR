#![allow(clippy::expect_used)]

use std::path::Path;
use std::process::{Command, Stdio};

include!("tac_native_http/behavior_request_path.rs");

struct RequestPathCases;

impl RequestPathCases {
    const TABLE: &'static str = include_str!("../../tests/fixtures/request-paths.json");
    const REFUSED: &'static str = "-";
    const TOO_LONG: usize = 2048;
    const SWIFT: &'static str = concat!(
        "import Foundation\n",
        include_str!("swift_yon_http/BehaviorRequestPath.swift"),
        "@main struct Caller { static func main() { while let line = readLine() { print(BehaviorRequestPath.written(line) ?? \"-\") } } }\n"
    );
    const KOTLIN: &'static str = concat!(
        include_str!("android_request_path.kt"),
        "fun main() = System.`in`.reader(Charsets.UTF_8).readLines().forEach { println(TacRequestPath.written(it) ?: \"-\") }\n"
    );
    const CSHARP: &'static str = concat!(
        "using System;\nusing System.Collections.Generic;\nusing System.Globalization;\nusing System.IO;\nusing System.Linq;\nusing System.Text;\n",
        include_str!("csharp_native/TacRequestPath.cs"),
        "public static class Caller { public static void Main() { var input = new StreamReader(Console.OpenStandardInput(), Encoding.UTF8); while (input.ReadLine() is { } line) Console.WriteLine(TacRequestPath.Written(line) ?? \"-\"); } }\n"
    );
    const CSHARP_PROJECT: &'static str = "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><TargetFramework>net9.0</TargetFramework><OutputType>Exe</OutputType><Nullable>disable</Nullable><InvariantGlobalization>true</InvariantGlobalization></PropertyGroup></Project>";

    fn all() -> Vec<(String, String)> {
        let table: Vec<serde_json::Value> = serde_json::from_str(Self::TABLE).expect("table");
        let long = (
            format!("/{}", "a".repeat(Self::TOO_LONG)),
            Self::REFUSED.to_owned(),
        );
        table.iter().map(Self::case).chain([long]).collect()
    }

    fn case(row: &serde_json::Value) -> (String, String) {
        let path = row["path"].as_str().expect("path").to_owned();
        let written = row["written"].as_str().unwrap_or(Self::REFUSED).to_owned();
        (path, written)
    }

    fn check(printed: &str) {
        let written: Vec<&str> = printed.lines().collect();
        let cases = Self::all();
        assert_eq!(written.len(), cases.len(), "{printed}");
        for ((path, expected), written) in cases.iter().zip(written) {
            assert_eq!(written, expected, "{path}");
        }
    }

    fn available(program: &str, flag: &str) -> bool {
        let found = Command::new(program)
            .arg(flag)
            .output()
            .is_ok_and(|output| output.status.success());
        if !found {
            eprintln!("skipping: {program} is unavailable");
        }
        found
    }

    fn built(command: &mut Command) {
        let output = command.output().expect("compiler");
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn answers(root: &Path, command: &mut Command) -> String {
        let paths: Vec<String> = Self::all().into_iter().map(|(path, _)| path).collect();
        let input = root.join("paths.txt");
        std::fs::write(&input, format!("{}\n", paths.join("\n"))).expect("input");
        let output = command
            .stdin(Stdio::from(std::fs::File::open(&input).expect("input")))
            .output()
            .expect("caller");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }
}

#[test]
fn a_native_rust_request_writes_names_in_its_path_once() {
    let written: Vec<String> = RequestPathCases::all()
        .iter()
        .map(|(path, _)| BehaviorRequestPath::written(path))
        .map(|written| written.unwrap_or_else(|| RequestPathCases::REFUSED.to_owned()))
        .collect();
    RequestPathCases::check(&written.join("\n"));
}

#[test]
fn a_native_swift_request_writes_names_in_its_path_once() {
    if !RequestPathCases::available("swiftc", "--version") {
        return;
    }
    let root = tempfile::tempdir().expect("folder");
    let source = root.path().join("caller.swift");
    let program = root.path().join("caller");
    std::fs::write(&source, RequestPathCases::SWIFT).expect("source");
    RequestPathCases::built(
        Command::new("swiftc")
            .args(["-parse-as-library", "-o"])
            .args([&program, &source]),
    );
    let printed = RequestPathCases::answers(root.path(), &mut Command::new(&program));
    RequestPathCases::check(&printed);
}

#[test]
fn a_native_kotlin_request_writes_names_in_its_path_once() {
    let tools = [
        RequestPathCases::available("kotlinc", "-version"),
        RequestPathCases::available("java", "-version"),
    ];
    if tools != [true, true] {
        return;
    }
    let root = tempfile::tempdir().expect("folder");
    let source = root.path().join("Caller.kt");
    let program = root.path().join("caller.jar");
    std::fs::write(&source, RequestPathCases::KOTLIN).expect("source");
    RequestPathCases::built(
        Command::new("kotlinc")
            .arg(&source)
            .args(["-include-runtime", "-d"])
            .arg(&program),
    );
    let printed =
        RequestPathCases::answers(root.path(), Command::new("java").arg("-jar").arg(&program));
    RequestPathCases::check(&printed);
}

#[test]
fn a_native_csharp_request_writes_names_in_its_path_once() {
    if !RequestPathCases::available("dotnet", "--version") {
        return;
    }
    let root = tempfile::tempdir().expect("folder");
    let project = root.path().join("caller");
    std::fs::create_dir(&project).expect("project");
    std::fs::write(project.join("Caller.cs"), RequestPathCases::CSHARP).expect("source");
    std::fs::write(
        project.join("Caller.csproj"),
        RequestPathCases::CSHARP_PROJECT,
    )
    .expect("project file");
    let printed = RequestPathCases::answers(
        root.path(),
        Command::new("dotnet")
            .args(["run", "--project"])
            .arg(&project),
    );
    RequestPathCases::check(&printed);
}
