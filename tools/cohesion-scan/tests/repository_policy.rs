use cohesion_scan::{FileTree, TextFiles};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use yaml_rust2::{Yaml, YamlLoader};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            Path::to_path_buf,
        )
}

fn collect_files(root: &Path, extension: &str) -> Result<Vec<PathBuf>, std::io::Error> {
    collect_files_of(root, &[extension])
}

fn collect_files_of(root: &Path, extensions: &[&str]) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut files = all_files(root)?;
    files.retain(|path| {
        let extension = path.extension().and_then(|value| value.to_str());
        extension.is_some_and(|value| extensions.contains(&value))
    });
    Ok(files)
}

fn all_files(root: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    FileTree::files(root).map_err(std::io::Error::other)
}

fn relative_markdown_links(contents: &str) -> Vec<&str> {
    let mut links = Vec::new();
    let mut fence = None;
    for line in contents.lines() {
        if fenced_code_line(line, &mut fence) {
            continue;
        }
        collect_line_links(line, &mut links);
    }
    links
}

fn fenced_code_line(line: &str, fence: &mut Option<(char, usize)>) -> bool {
    let text = line.trim_start_matches(' ');
    if line.len() - text.len() > 3 || text.starts_with('\t') {
        return fence.is_some();
    }
    let marker = text.chars().next().unwrap_or(' ');
    let length = text.chars().take_while(|value| *value == marker).count();
    let is_marker = matches!(marker, '`' | '~') && length >= 3;
    if let Some((opened, minimum)) = *fence {
        if is_marker && marker == opened && length >= minimum && text[length..].trim().is_empty() {
            *fence = None;
        }
        return true;
    }
    if !is_marker || (marker == '`' && text[length..].contains('`')) {
        return false;
    }
    *fence = Some((marker, length));
    true
}

fn collect_line_links<'a>(line: &'a str, links: &mut Vec<&'a str>) {
    for tail in line.split("](").skip(1) {
        let Some(target) = tail.split(')').next() else {
            continue;
        };
        let target = target.trim();
        if target.is_empty()
            || target.starts_with('#')
            || target.contains("://")
            || target.starts_with("mailto:")
        {
            continue;
        }
        links.push(target);
    }
}

#[test]
fn document_links_ignore_fenced_code_without_hiding_real_links() {
    let source = "[before](before.md)\n```go\nBehaviorsProperties[CatalogSettings](application)\n```\n[after](after.md)\n~~~~text\n[example](not-a-link)\n~~~\n[still code](not-a-link-either)\n~~~~\n[final](final.md)\n";
    assert_eq!(
        relative_markdown_links(source),
        ["before.md", "after.md", "final.md"]
    );
}

#[test]
fn document_links_accept_up_to_three_spaces_before_fences() {
    for width in 0..=3 {
        let indent = " ".repeat(width);
        for marker in ["```", "~~~"] {
            let source = format!(
                "[before](before.md)\n{indent}{marker}go\n[code](ignored)\n{indent}{marker}\n[after](after.md)\n"
            );
            assert_eq!(relative_markdown_links(&source), ["before.md", "after.md"]);
        }
    }
}

#[test]
fn document_links_do_not_open_indented_or_invalid_backtick_fences() {
    for opening in ["    ```go", "\t```go", "   \t```go", "```go`value"] {
        let source = format!("{opening}\n\n[real](real.md)\n");
        assert_eq!(relative_markdown_links(&source), ["real.md"], "{opening:?}");
    }
}

#[test]
fn document_links_do_not_close_on_indented_fences() {
    for indent in ["    ", "\t", "   \t"] {
        let source = format!("```go\n{indent}```\n[still code](ignored)\n```\n[after](after.md)\n");
        assert_eq!(relative_markdown_links(&source), ["after.md"], "{indent:?}");
    }
}

#[test]
fn document_links_allow_backticks_in_tilde_fence_info() {
    let source = "~~~`go`\n[code](ignored)\n~~~\n[after](after.md)\n";
    assert_eq!(relative_markdown_links(source), ["after.md"]);
}

#[test]
fn required_foundation_documents_are_present_and_substantive()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let required = [
        "CLAUDE.md",
        "CHANGELOG.md",
        "CODE_OF_CONDUCT.md",
        "CONTEXT.md",
        "CONTRIBUTING.md",
        "GOVERNANCE.md",
        "README.md",
        "SECURITY.md",
        "SUPPORT.md",
        "docs/ENGINEERING_STANDARDS.md",
        "docs/PHASE_1_EVIDENCE.md",
        "docs/PHASE_1_SPEC.md",
        "docs/PHASE_2_EVIDENCE.md",
        "docs/PHASE_2_SPEC.md",
        "docs/PHASE_3_EVIDENCE.md",
        "docs/PHASE_3_IMPLEMENTATION_PLAN.md",
        "docs/PHASE_3_SPEC.md",
        "docs/PHASE_4_EVIDENCE.md",
        "docs/PHASE_4_IMPLEMENTATION_PLAN.md",
        "docs/PHASE_4_SPEC.md",
        "docs/PROJECT_PLAN.md",
        "docs/RELEASE_ENGINEERING.md",
        "docs/SUPPORT_TIERS.md",
        "docs/THREAT_MODEL.md",
        "docs/architecture/OVERVIEW.md",
    ];

    for relative in required {
        let contents = fs::read_to_string(root.join(relative))?;
        assert!(
            contents.lines().count() >= 10,
            "{relative} is missing or not substantive"
        );
    }

    Ok(())
}

#[test]
fn a_local_gate_builds_the_release_binary() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let release = "build --release --locked -p kwyckr-cli --bin kwyckr";
    let artifact = fs::read_to_string(root.join("scripts/release/build-artifact.sh"))?;
    let package = fs::read_to_string(root.join("package.json"))?;
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    assert!(
        artifact.contains(&format!("({release})")),
        "build-artifact.sh changed what it ships"
    );
    assert!(
        package.contains(&format!("\"test:release-build\": \"cargo {release}\"")),
        "package.json has no test:release-build gate for the release build"
    );
    assert!(
        workflow.contains(&format!("cargo auditable {release}")),
        "rust-ci.yml builds something else than the release binary"
    );
    Ok(())
}

#[test]
fn ci_takes_kyckr_from_kyckr_at_one_full_pinned_commit() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let binaries = fs::read_to_string(root.join("scripts/product-binaries.mjs"))?;
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    let publish = fs::read_to_string(root.join(".github/workflows/publish.yml"))?;
    let pin = pinned_kyckr_revision(&binaries)
        .ok_or("scripts/product-binaries.mjs has no backendRevision")?;
    assert!(
        is_full_commit(pin),
        "backendRevision must be a full 40-character commit, not {pin:?}"
    );
    assert!(
        workflow.contains("node scripts/ci/install-kyckr.mjs"),
        "rust-ci.yml must install kyckr through scripts/ci/install-kyckr.mjs"
    );
    assert!(
        !workflow.contains("-p kyckr-cli"),
        "rust-ci.yml must not build kyckr from this repository"
    );
    assert!(
        !publish.contains("-p kyckr-cli"),
        "publish.yml must not build or release kyckr from this repository"
    );
    assert!(
        !workflow.contains("d31ma/KYCKR"),
        "rust-ci.yml must not name a KYCKR revision of its own; the pin lives in backendRevision"
    );
    Ok(())
}

fn pinned_kyckr_revision(binaries: &str) -> Option<&str> {
    let start = binaries.split("static backendRevision = '").nth(1)?;
    start.split('\'').next()
}

fn is_full_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[test]
fn release_artifact_inputs_are_present_and_nonempty() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    for relative in ["LICENSE", "NOTICE", "VERSION", "docs/SUPPORT_TIERS.md"] {
        let contents = fs::read(root.join(relative))?;
        assert!(!contents.is_empty(), "{relative} is empty");
    }
    Ok(())
}

#[test]
fn every_phase7_fuzz_boundary_has_a_target_seed_and_ci_campaign()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let manifest = fs::read_to_string(root.join("fuzz/Cargo.toml"))?;
    let lockfile = fs::read_to_string(root.join("fuzz/Cargo.lock"))?;
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    let scheduled = fs::read_to_string(root.join(".github/workflows/fuzz-scheduled.yml"))?;

    assert!(manifest.contains("libfuzzer-sys = \"=0.4.10\""));
    assert!(lockfile.contains("name = \"libfuzzer-sys\""));
    for target in ["template_frontend", "native_planner", "tac_annotations"] {
        assert!(manifest.contains(&format!("name = \"{target}\"")));
        assert!(
            root.join(format!("fuzz/fuzz_targets/{target}.rs"))
                .is_file()
        );
        let seeds = fs::read_dir(root.join(format!("fuzz/corpus/{target}")))?
            .collect::<Result<Vec<_>, _>>()?;
        assert!(!seeds.is_empty(), "{target} has no hand-written seed");
    }
    assert!(workflow.contains("for target in template_frontend native_planner tac_annotations"));
    assert!(workflow.contains("-max_total_time=${FUZZ_SECONDS}"));
    assert!(scheduled.contains("name: Fuzz ${{ matrix.target }}"));
    assert!(scheduled.contains("target: [template_frontend, native_planner, tac_annotations]"));
    assert!(scheduled.contains("path: fuzz/corpus/${{ matrix.target }}"));
    assert!(scheduled.contains("actions/cache/restore@caa296126883cff596d87d8935842f9db880ef25"));
    assert!(scheduled.contains("actions/cache/save@caa296126883cff596d87d8935842f9db880ef25"));
    assert!(
        scheduled
            .contains("fuzz-corpus-${{ runner.os }}-${{ matrix.target }}-${{ github.run_id }}")
    );
    Ok(())
}

#[test]
fn architecture_adrs_have_final_statuses_and_are_numbered() -> Result<(), Box<dyn std::error::Error>>
{
    let root = repository_root();
    let adrs = collect_files(&root.join("docs/adr"), "md")?;
    let numbered = adrs
        .iter()
        .filter(|path| is_numbered_adr(path))
        .collect::<Vec<_>>();

    assert!(!numbered.is_empty());
    for (index, adr) in numbered.into_iter().enumerate() {
        let expected_prefix = format!("{:04}-", index + 1);
        assert!(
            adr.file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.starts_with(&expected_prefix)),
            "{} is not the expected ADR {expected_prefix}",
            adr.display()
        );
        let contents = fs::read_to_string(adr)?;
        assert!(
            contents
                .lines()
                .take(12)
                .any(|line| line.contains("Accepted") || line.contains("Superseded")),
            "{} has no final status",
            adr.display()
        );
    }

    Ok(())
}

fn is_numbered_adr(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let bytes = name.as_bytes();
    bytes.len() > 5 && bytes[..4].iter().all(u8::is_ascii_digit) && bytes[4] == b'-'
}

#[test]
fn github_actions_are_pinned_to_full_commits() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflows = collect_files(&root.join(".github/workflows"), "yml")?;

    for workflow in workflows {
        let contents = fs::read_to_string(&workflow)?;
        assert_pinned_actions(&root, &workflow, &contents);
    }
    Ok(())
}

#[test]
fn the_workflow_folder_holds_exactly_the_parsed_workflows() -> Result<(), Box<dyn std::error::Error>>
{
    let expected = [
        "fuzz-scheduled.yml",
        "publish.yml",
        "ruby-runtime.yml",
        "rust-ci.yml",
        "site-deploy.yml",
    ]
    .map(String::from);
    assert_eq!(workflow_file_names()?, BTreeSet::from(expected));
    Ok(())
}

#[test]
fn the_rust_ci_workflow_parses_as_yaml_with_jobs() -> Result<(), Box<dyn std::error::Error>> {
    parsed_workflow("rust-ci.yml")?;
    Ok(())
}

#[test]
fn the_publish_workflow_parses_as_yaml_with_jobs() -> Result<(), Box<dyn std::error::Error>> {
    parsed_workflow("publish.yml")?;
    Ok(())
}

#[test]
fn the_ruby_runtime_workflow_parses_as_yaml_with_jobs() -> Result<(), Box<dyn std::error::Error>> {
    parsed_workflow("ruby-runtime.yml")?;
    Ok(())
}

#[test]
fn the_site_deploy_workflow_parses_as_yaml_with_jobs() -> Result<(), Box<dyn std::error::Error>> {
    parsed_workflow("site-deploy.yml")?;
    Ok(())
}

#[test]
fn the_site_zip_has_the_kwyckr_name_in_both_workflows() -> Result<(), Box<dyn std::error::Error>> {
    let expected = "kwyckr-site";
    for name in ["publish.yml", "site-deploy.yml"] {
        let workflow = parsed_workflow(name)?;
        assert_eq!(
            workflow["env"]["SITE_ASSET_PREFIX"].as_str(),
            Some(expected),
            "{name} names the site zip through SITE_ASSET_PREFIX: {expected}"
        );
    }
    Ok(())
}

#[test]
fn no_workflow_script_or_document_names_the_old_tachyon_site_zip()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let mut files = Vec::new();
    let folders: [(&str, &[&str]); 3] = [
        (".github", &["yml", "json"]),
        ("scripts", &["mjs", "js", "sh"]),
        ("docs", &["md"]),
    ];
    for (folder, extensions) in folders {
        files.extend(collect_files_of(&root.join(folder), extensions)?);
    }
    files.push(root.join("README.md"));
    files.push(root.join("CONTRIBUTING.md"));
    let mut offenders = Vec::new();
    let texts = TextFiles::read(&files)?;
    for (file, contents) in files.iter().zip(&texts) {
        for (index, line) in contents.lines().enumerate() {
            let without_role = line.replace("tachyon-site-deploy-production", "");
            if without_role.contains("tachyon-site") {
                offenders.push(format!("{}:{}", file.display(), index + 1));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "the site zip is kwyckr-site-<version>.zip; these lines still name tachyon-site: {offenders:?}"
    );
    Ok(())
}

#[test]
fn a_release_never_starts_the_site_deploy_and_a_person_still_can()
-> Result<(), Box<dyn std::error::Error>> {
    let deploy = parsed_workflow("site-deploy.yml")?;
    let triggers: Vec<&str> = deploy["on"]
        .as_hash()
        .ok_or("site-deploy.yml lists its triggers as a mapping")?
        .keys()
        .filter_map(Yaml::as_str)
        .collect();
    assert_eq!(
        triggers,
        ["workflow_dispatch"],
        "only a person starts site-deploy.yml"
    );
    let inputs = &deploy["on"]["workflow_dispatch"]["inputs"];
    assert_eq!(inputs["version"]["required"].as_bool(), Some(true));
    assert_eq!(inputs["target"]["default"].as_str(), Some("after-staging"));
    let deploy_commands = step_commands(&deploy["jobs"]["deploy-production"]);
    assert!(
        deploy_commands
            .iter()
            .any(|run| run.contains("scripts/site-deploy.mjs deploy")),
        "a start by hand still deploys the site"
    );

    let publish = fs::read_to_string(repository_root().join(".github/workflows/publish.yml"))?;
    for start in [
        "site-deploy.yml",
        "gh workflow run",
        "site-deploy.mjs deploy",
    ] {
        assert!(
            !publish.contains(start),
            "publish.yml must not start the site deploy: {start}"
        );
    }
    Ok(())
}

#[test]
fn the_fuzz_workflow_parses_as_yaml_with_jobs() -> Result<(), Box<dyn std::error::Error>> {
    parsed_workflow("fuzz-scheduled.yml")?;
    Ok(())
}

#[test]
fn the_only_token_minting_job_refuses_pull_requests_from_forks()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let contents = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    let workflow = parsed_workflow("rust-ci.yml")?;
    let job = &workflow["jobs"]["release-lifecycle"];
    assert_eq!(contents.matches("id-token:").count(), 1);
    assert!(!contents.contains("write-all"));
    assert_eq!(job["permissions"]["id-token"].as_str(), Some("write"));
    assert_eq!(
        job["if"].as_str(),
        Some(
            "(github.event_name != 'pull_request' || ((github.head_ref == 'develop' || startsWith(github.head_ref, 'release/')) && github.event.pull_request.head.repo.full_name == github.repository)) && (!inputs.jobs || contains(format(',{0},', inputs.jobs), ',release-lifecycle,'))"
        )
    );
    Ok(())
}

#[test]
fn every_job_testing_kwyckr_installs_typescript_first() -> Result<(), Box<dyn std::error::Error>> {
    let workflow = parsed_workflow("rust-ci.yml")?;
    let jobs = workflow["jobs"].as_hash().ok_or("rust-ci.yml has jobs")?;
    let mut checked = 0;
    for (name, job) in jobs {
        let runs = step_commands(job);
        let Some(first_test) = runs.iter().position(|run| tests_kwyckr(run)) else {
            continue;
        };
        checked += 1;
        assert!(
            runs[..first_test]
                .iter()
                .any(|run| installs_typescript(run)),
            "job {name:?} tests kwyckr before it installs the pinned TypeScript compiler"
        );
    }
    assert!(
        checked >= 4,
        "the native, macos-native, sanitizers and coverage jobs test kwyckr"
    );
    Ok(())
}

fn step_commands(job: &Yaml) -> Vec<&str> {
    job["steps"]
        .as_vec()
        .map(|steps| {
            steps
                .iter()
                .filter_map(|step| step["run"].as_str())
                .collect()
        })
        .unwrap_or_default()
}

fn tests_kwyckr(run: &str) -> bool {
    let tests = [" test ", "nextest", "llvm-cov"]
        .iter()
        .any(|command| run.contains(command));
    let covers_kwyckr = names_the_kwyckr_package(run) || run.contains("--workspace");
    run.contains("cargo") && tests && covers_kwyckr
}

fn names_the_kwyckr_package(run: &str) -> bool {
    let words: Vec<&str> = run.split_whitespace().collect();
    words.windows(2).any(|pair| pair == ["-p", "kwyckr"])
}

fn installs_typescript(run: &str) -> bool {
    run.contains("npm install --no-save typescript@")
        || run.contains("bun install --frozen-lockfile")
}

fn parsed_workflow(name: &str) -> Result<Yaml, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(repository_root().join(".github/workflows").join(name))?;
    let mut documents = YamlLoader::load_from_str(&contents)
        .map_err(|error| format!("{name} is not valid YAML: {error}"))?;
    assert_eq!(documents.len(), 1, "{name} holds one YAML document");
    let workflow = documents.remove(0);
    assert!(
        workflow["jobs"]
            .as_hash()
            .is_some_and(|jobs| !jobs.is_empty()),
        "{name} declares its jobs as a mapping"
    );
    Ok(workflow)
}

fn workflow_file_names() -> Result<BTreeSet<String>, std::io::Error> {
    let directory = repository_root().join(".github/workflows");
    let mut files = collect_files(&directory, "yml")?;
    files.extend(collect_files(&directory, "yaml")?);
    Ok(files
        .iter()
        .filter_map(|file| file.file_name()?.to_str().map(str::to_owned))
        .collect())
}

#[test]
fn workflow_parse_check_rejects_a_plain_scalar_ending_in_a_colon() {
    let workflow = "jobs:\n  native:\n    steps:\n      - run: cargo nextest run storage::\n";
    assert!(YamlLoader::load_from_str(workflow).is_err());
}

fn assert_pinned_actions(root: &Path, workflow: &Path, contents: &str) {
    for line in contents.lines() {
        let Some(action) = line.trim().strip_prefix("uses: ") else {
            continue;
        };
        if let Some(local) = action
            .split_whitespace()
            .next()
            .filter(|value| value.starts_with("./"))
        {
            assert!(
                root.join(local.trim_start_matches("./")).exists(),
                "{} references a missing local workflow: {action}",
                workflow.display()
            );
            continue;
        }
        let revision = action
            .split('#')
            .next()
            .and_then(|value| value.rsplit_once('@'))
            .map(|(_, revision)| revision.trim())
            .unwrap_or_default();
        assert!(
            revision.len() == 40 && revision.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{} contains an unpinned action: {action}",
            workflow.display()
        );
    }
}

#[test]
fn removed_environment_namespaces_do_not_return() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let mut files = Vec::new();
    for directory in [".github", "crates", "scripts", "website/tests"] {
        files.extend(collect_files_of(
            &root.join(directory),
            &["js", "mjs", "ps1", "rs", "sh", "ts", "yaml", "yml"],
        )?);
    }
    files.retain(|file| {
        !file
            .components()
            .any(|component| component.as_os_str() == "fixtures")
    });

    let old_namespace = ["TACH", "YON_"].concat();
    let removed_data_namespace = ["FY", "LO_"].concat();
    let removed_packaging_name = ["YON", "_DIST_PATH"].concat();
    let forbidden = [
        format!("process.env.{old_namespace}"),
        format!("std::env::var(\"{old_namespace}"),
        format!("std::env::var_os(\"{old_namespace}"),
        format!(".env(\"{old_namespace}"),
        format!(".env_remove(\"{old_namespace}"),
        format!("env!(\"{old_namespace}"),
        format!("cargo:rustc-env={old_namespace}"),
        format!("$env:{old_namespace}"),
        format!("${{{old_namespace}"),
    ];
    let mut violations = Vec::new();
    let texts = TextFiles::read(&files)?;
    for (file, contents) in files.iter().zip(&texts) {
        for (index, line) in contents.lines().enumerate() {
            let workflow_environment = line
                .trim_start()
                .strip_prefix(&old_namespace)
                .is_some_and(|value| value.contains(':'));
            if workflow_environment
                || forbidden.iter().any(|pattern| line.contains(pattern))
                || line.contains(&removed_data_namespace)
                || line.contains(&removed_packaging_name)
            {
                violations.push(format!("{}:{}", file.display(), index + 1));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "removed namespaces of environment variables must not return: {violations:?}"
    );
    Ok(())
}

#[test]
fn test_and_script_settings_use_no_old_tool_name() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let kept = fs::read_to_string(root.join("tools/cohesion-scan/tests/kept_setting_names.txt"))?;
    let kept: BTreeSet<&str> = kept.lines().collect();
    let every_old_name: &[&str] = &["TAC_", "TACHYON_", "SNIPPET_HOST_TY"];
    let mut found = Vec::new();
    for (folder, prefixes) in [
        (".github", every_old_name),
        ("crates", &["TAC_"]),
        ("runtimes", every_old_name),
        ("scripts", every_old_name),
        ("website/runner", every_old_name),
        ("website/scripts", every_old_name),
        ("website/tests", every_old_name),
    ] {
        let paths = collect_files_of(
            &root.join(folder),
            &[
                "js", "json", "mjs", "ps1", "py", "rb", "rs", "sh", "swift", "ts", "yaml", "yml",
            ],
        )?;
        let texts = TextFiles::read(&paths)?;
        for (path, contents) in paths.iter().zip(&texts) {
            let names = old_setting_names(contents, prefixes, &kept);
            found.extend(names.map(|name| format!("{}: {name}", path.display())));
        }
    }
    assert!(
        found.is_empty(),
        "a test or script setting starts with KWYCKR_, not with an old tool name: {found:#?}"
    );
    Ok(())
}

#[test]
fn guides_teach_no_protection_setting_that_the_server_ignores()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let mut paths = collect_files_of(&root.join("website/content"), &["json", "sh", "txt"])?;
    paths.extend(collect_files(&root.join("docs"), "md")?);
    paths.retain(|path| !is_dated_record(path));
    paths.extend(["CONTEXT.md", "README.md", "website/README.md"].map(|name| root.join(name)));
    let texts = TextFiles::read(&paths)?;
    let found: Vec<String> = paths
        .iter()
        .zip(&texts)
        .filter(|(_, contents)| contents.split("\n\n").any(teaches_an_ignored_protection))
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert!(
        found.is_empty(),
        "the server reads isolation and egress settings from server/application.json only: {found:#?}"
    );
    Ok(())
}

fn is_dated_record(path: &Path) -> bool {
    let name = path.file_name().and_then(|value| value.to_str());
    path.components().any(|part| part.as_os_str() == "adr")
        || name.is_some_and(|value| value == "SUPPORT_TIERS.md" || value.ends_with("_EVIDENCE.md"))
}

fn teaches_an_ignored_protection(paragraph: &str) -> bool {
    let ignored = [
        "YON_ISOLATION",
        "YON_EGRESS_ENFORCEMENT",
        "YON_WARM_",
        "YON_FIRECRACKER_",
    ];
    let true_today = [
        "no effect",
        "is not read",
        "A .env file that sets a name of the Server's own processes is refused",
    ];
    ignored.iter().any(|name| paragraph.contains(name))
        && !true_today.iter().any(|words| paragraph.contains(words))
}

#[test]
fn the_ignored_protection_check_reads_whole_paragraphs() {
    assert!(teaches_an_ignored_protection(
        "export YON_ISOLATION=process"
    ));
    assert!(!teaches_an_ignored_protection(
        "The old `YON_ISOLATION` variable\nhas no effect."
    ));
    assert!(!teaches_an_ignored_protection(
        "Set `handlers.isolation.mode`."
    ));
}

fn old_setting_names<'text>(
    contents: &'text str,
    prefixes: &'text [&'text str],
    kept: &'text BTreeSet<&str>,
) -> impl Iterator<Item = &'text str> {
    contents
        .split(|character: char| !is_name_character(character))
        .map(|word| word.trim_start_matches("TEST_RUNNER_"))
        .filter(move |word| prefixes.iter().any(|prefix| word.starts_with(prefix)))
        .filter(move |word| !kept.contains(word))
}

#[test]
fn the_old_setting_check_reads_whole_names() {
    let kept = BTreeSet::from(["TAC_KEPT"]);
    let text = "TEST_RUNNER_TAC_ONE=1 ${TAC_TWO:-x} process.env.TAC_KEPT STAC_K KWYCKR_TEST_TAC_X";
    let names: Vec<&str> = old_setting_names(text, &["TAC_"], &kept).collect();
    assert_eq!(names, ["TAC_ONE", "TAC_TWO"]);
}

#[test]
fn legacy_framework_tree_cannot_return() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    for relative in [
        "src",
        "tests",
        "scripts/bench",
        "scripts/install-vendor-bins.sh",
        "scripts/typecheck.js",
        "scripts/windows-native-compile-smoke.js",
        "bunfig.toml",
        "tsconfig.json",
        "tsconfig.base.json",
        "tsconfig.src.json",
        "tsconfig.tests.json",
        "tsconfig.website.json",
    ] {
        assert!(
            !root.join(relative).exists(),
            "legacy implementation path returned: {relative}"
        );
    }

    let package = fs::read_to_string(root.join("package.json"))?;
    for legacy_command in ["src/cli/", "bun test ./tests", "tests/.env.test"] {
        assert!(
            !package.contains(legacy_command),
            "legacy package command returned: {legacy_command}"
        );
    }
    assert!(root.join("types/app-env.d.ts").is_file());
    assert!(root.join("scripts/fixtures/migration-fullstack").is_dir());

    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    assert!(workflow.contains("Rewrite-only repository policy"));
    assert!(workflow.contains("scripts/fixtures/migration-fullstack"));
    assert!(!workflow.contains("d31ma/TACHYON/releases/download"));
    Ok(())
}

#[test]
fn release_tools_and_install_docs_use_the_kwyckr_repository()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    for relative in [
        "scripts/release/lifecycle-drill.sh",
        "README.md",
        "docs/RELEASE_ENGINEERING.md",
        "docs/SELF_HOSTED_RUNNERS.md",
    ] {
        let contents = fs::read_to_string(root.join(relative))?.to_lowercase();
        assert!(
            !contents.contains("d31ma/tachyon"),
            "{relative} still names the old TACHYON repository"
        );
        assert!(
            contents.contains("d31ma/kwyckr"),
            "{relative} must name d31ma/KWYCKR"
        );
    }
    Ok(())
}

#[test]
fn the_clients_folder_is_named_only_where_it_stays_an_alias()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let allowed = [
        "crates/kwyckr-migrate/src/migrate.rs",
        "crates/kwyckr-migrate/src/migrate/fix/route_tests.rs",
        "crates/kwyckr/src/template/service.rs",
    ];
    let mut files = collect_files(&root.join("crates"), "rs")?;
    files.extend(collect_files(&root.join("scripts"), "mjs")?);
    let mut stale = Vec::new();
    let texts = TextFiles::read(&files)?;
    for (file, contents) in files.iter().zip(&texts) {
        let relative = file
            .strip_prefix(&root)?
            .to_string_lossy()
            .replace('\\', "/");
        let names_old_folder =
            contents.contains("client/clients") || contents.contains("server/clients");
        if names_old_folder && !allowed.contains(&relative.as_str()) {
            stale.push(relative);
        }
    }
    assert!(
        stale.is_empty(),
        "outbound clients live in client/remotes or server/remotes (ADR 0088); clients/ stays only as an alias: {stale:?}"
    );
    Ok(())
}

#[test]
fn stable_release_is_tag_gated_and_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/publish.yml"))?;
    let unix_installer = fs::read_to_string(root.join("install.sh"))?;
    let windows_installer = fs::read_to_string(root.join("install.ps1"))?;

    assert!(workflow.contains("tags:"));
    assert!(workflow.contains("workflow_dispatch:"));
    assert!(!workflow.contains("branches: [main]"));
    assert!(workflow.contains("RELEASE_TAG: ${{ inputs.tag || github.ref_name }}"));
    assert!(workflow.contains("DEFAULT_BRANCH: ${{ github.event.repository.default_branch }}"));
    assert!(workflow.matches("contents: write").count() >= 4);
    assert!(workflow.contains("git cat-file -t"));
    assert!(workflow.contains("uses: ./.github/workflows/rust-ci.yml"));
    assert!(workflow.contains("--verify-tag --draft"));
    assert!(workflow.contains("gh attestation verify"));
    assert!(workflow.contains("cosign verify-blob"));
    assert!(workflow.contains("sha256sum --check --strict SHA256SUMS"));
    assert!(workflow.contains("release-bad"));
    assert!(
        workflow
            .contains("Copy-Item \"release/$env:ASSET.sha256\" \"release-bad/$env:ASSET.sha256\"")
    );
    assert!(workflow.contains("[IO.File]::AppendAllText"));
    assert!(workflow.contains("Checksum mismatch for $env:ASSET. Aborting."));
    assert!(
        workflow.contains("gh release download \"${TAG}\" --repo \"${REPOSITORY}\" --dir release")
    );
    assert!(
        workflow
            .contains("gh release edit \"${TAG}\" --repo \"${REPOSITORY}\" --draft=false --latest")
    );
    assert!(workflow.contains("failed upgrade replaced the installed executable"));
    assert!(workflow.contains("./scripts/release/lifecycle-drill.sh --candidate"));
    assert!(!workflow.contains("environment: packages-prod"));
    assert!(workflow.contains("needs.verify-release.result == 'success'"));

    assert!(unix_installer.contains("No checksum published for ${asset}. Aborting."));
    assert!(unix_installer.contains("mktemp \"${dest}/.kwyckr.download.XXXXXX\""));
    assert!(unix_installer.contains("chmod 0755 \"$tmp\""));
    assert!(unix_installer.contains("mv \"$tmp\" \"$dest/kwyckr\""));
    assert!(!unix_installer.contains("mktemp -d"));
    assert!(windows_installer.contains("No checksum published for $asset. Aborting."));
    assert!(windows_installer.contains("[Text.Encoding]::UTF8.GetString($sumsContent)"));
    assert!(!windows_installer.contains("Could not verify checksum"));
    assert!(windows_installer.contains("[IO.File]::Replace($download, $exe, $backup)"));
    assert!(!windows_installer.contains("-OutFile $exe"));
    assert!(!unix_installer.contains("d31ma/Fylo"));
    assert!(!windows_installer.contains("d31ma/Fylo"));
    assert!(!unix_installer.contains("releases/latest/download/install.sh"));
    assert!(!windows_installer.contains("releases/latest/download/install.ps1"));
    Ok(())
}

#[test]
fn every_lifecycle_drill_installs_node_and_bun_before_it_runs()
-> Result<(), Box<dyn std::error::Error>> {
    let mut checked = 0;
    for name in ["publish.yml", "rust-ci.yml"] {
        let workflow = parsed_workflow(name)?;
        let jobs = workflow["jobs"].as_hash().ok_or("the workflow has jobs")?;
        for (job_name, job) in jobs {
            let steps = job["steps"].as_vec().map(Vec::as_slice).unwrap_or_default();
            let Some(drill) = steps.iter().position(|step| {
                step["run"]
                    .as_str()
                    .is_some_and(|run| run.contains("lifecycle-drill.sh"))
            }) else {
                continue;
            };
            checked += 1;
            let before = &steps[..drill];
            assert!(
                before.iter().any(|step| pins_setup_action(
                    step,
                    "actions/setup-node@",
                    "node-version"
                )),
                "{name}: job {job_name:?} runs the lifecycle drill before it installs a pinned Node"
            );
            assert!(
                before.iter().any(|step| pins_setup_action(
                    step,
                    "oven-sh/setup-bun@",
                    "bun-version"
                )),
                "{name}: job {job_name:?} runs the lifecycle drill before it installs a pinned Bun, which the sample app's start requires"
            );
        }
    }
    assert_eq!(
        checked, 2,
        "publish.yml's build job and rust-ci.yml's release-lifecycle job run the lifecycle drill"
    );
    Ok(())
}

fn pins_setup_action(step: &Yaml, action: &str, version_input: &str) -> bool {
    let uses_action = step["uses"]
        .as_str()
        .is_some_and(|uses| uses.starts_with(action));
    uses_action && step["with"][version_input].as_str().is_some()
}

#[test]
fn a_publish_dry_run_never_attests_stages_or_publishes() -> Result<(), Box<dyn std::error::Error>> {
    let workflow = parsed_workflow("publish.yml")?;
    let jobs = &workflow["jobs"];
    let dry_run = &workflow["on"]["workflow_dispatch"]["inputs"]["dry_run"];
    assert_eq!(dry_run["type"].as_str(), Some("boolean"));
    assert_eq!(dry_run["default"].as_bool(), Some(false));
    assert_eq!(
        jobs["qualification"]["if"].as_str(),
        Some("github.event_name == 'push'")
    );
    assert_eq!(
        jobs["sbom"]["if"].as_str(),
        Some("github.event_name == 'push'")
    );
    assert_eq!(
        jobs["stage-release"]["if"].as_str(),
        Some("github.event_name == 'push'")
    );
    assert!(
        jobs["publish"]["if"]
            .as_str()
            .is_some_and(|condition| condition.contains("!inputs.dry_run &&")),
        "the publish job never runs for a dry run"
    );

    let dry_identity = jobs["validate"]["steps"]
        .as_vec()
        .ok_or("validate has steps")?
        .iter()
        .find(|step| step["id"].as_str() == Some("dry-run-identity"))
        .ok_or("validate reads a dry run's version in its own step")?;
    assert_eq!(dry_identity["if"].as_str(), Some("inputs.dry_run"));
    assert!(
        dry_identity["run"]
            .as_str()
            .is_some_and(|run| run.contains("test -z \"${TAG_INPUT}\"")),
        "a dry run refuses a release tag"
    );

    let release_actions = [
        "actions/attest-build-provenance@",
        "sigstore/cosign-installer@",
    ];
    let release_commands = [
        "gh release download",
        "gh attestation verify",
        "cosign verify-blob",
    ];
    let cosign_steps = [
        "Install pinned Sigstore client",
        "Verify workflow-identity signatures",
    ];
    let mut guarded = 0;
    let mut skipped_on_windows_arm64 = 0;
    for job_name in ["validate", "build", "verify-release"] {
        for step in jobs[job_name]["steps"]
            .as_vec()
            .ok_or("the job has steps")?
        {
            let uses = step["uses"].as_str().unwrap_or_default();
            let run = step["run"].as_str().unwrap_or_default();
            let touches_a_release = release_actions
                .iter()
                .any(|action| uses.starts_with(action))
                || release_commands.iter().any(|command| run.contains(command))
                || run.contains("gh release view");
            if !touches_a_release {
                continue;
            }
            guarded += 1;
            let step_name = step["name"].as_str().unwrap_or_default();
            let cosign_has_no_windows_arm64_build =
                job_name == "verify-release" && cosign_steps.contains(&step_name);
            let expected_guard = if cosign_has_no_windows_arm64_build {
                skipped_on_windows_arm64 += 1;
                "${{ !inputs.dry_run && matrix.os != 'windows-arm64' }}"
            } else {
                "${{ !inputs.dry_run }}"
            };
            assert_eq!(
                step["if"].as_str(),
                Some(expected_guard),
                "{job_name}: step {step_name:?} attests, signs, or reads a release, so a dry run skips it"
            );
        }
    }
    assert_eq!(
        guarded, 6,
        "validate's identity check, build's attestation, and verify-release's download, attestation, cosign install and signature checks"
    );
    assert_eq!(
        skipped_on_windows_arm64, 2,
        "only verify-release's cosign install and signature check skip windows-arm64, where cosign has no build; the other verify jobs check every asset's signature"
    );
    Ok(())
}

#[test]
fn release_signatures_and_downloads_use_the_current_repository_name()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/publish.yml"))?;
    let unix_installer = fs::read_to_string(root.join("install.sh"))?;
    let windows_installer = fs::read_to_string(root.join("install.ps1"))?;
    let manifest = fs::read_to_string(root.join("Cargo.toml"))?;

    assert!(workflow.contains(
        "--certificate-identity-regexp '^https://github.com/d31ma/KWYCKR/.github/workflows/publish.yml@refs/tags/v'"
    ));
    assert!(!workflow.contains("d31ma/Tachyon"));
    assert!(unix_installer.contains("REPO=\"d31ma/KWYCKR\""));
    assert!(windows_installer.contains("$repo = 'd31ma/KWYCKR'"));
    assert!(manifest.contains("repository = \"https://github.com/d31ma/KWYCKR\""));
    Ok(())
}

#[test]
fn the_release_title_and_installer_texts_hold_no_old_tool_name()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/publish.yml"))?;
    let titles = workflow
        .lines()
        .filter(|line| line.contains("--title"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(titles.contains("--title \"KWYCKR ${VERSION}\""));
    let archive = fs::read_to_string(root.join("scripts/release/build-artifact.sh"))?;
    let notes = archive
        .split_once("/INSTALL.md\" <<EOF\n")
        .and_then(|(_, rest)| rest.split_once("\nEOF\n"))
        .map(|(notes, _)| notes.to_owned())
        .ok_or("build-artifact.sh writes INSTALL.md")?;
    let texts = [
        ("the release title", titles),
        ("INSTALL.md", notes),
        ("install.sh", fs::read_to_string(root.join("install.sh"))?),
        ("install.ps1", fs::read_to_string(root.join("install.ps1"))?),
    ];
    let offenders: Vec<String> = texts
        .iter()
        .flat_map(|(name, text)| {
            text.lines()
                .filter(|line| names_an_old_tool(line))
                .map(move |line| format!("{name}: {}", line.trim()))
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "a release publishes these texts, and they still hold an old tool name: {offenders:#?}"
    );
    Ok(())
}

fn names_an_old_tool(line: &str) -> bool {
    line.to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .any(|word| {
            word.contains(&["tach", "yon"].concat())
                || word.contains(&["fy", "lo"].concat())
                || word.contains(&["dy", "ckr"].concat())
                || ["tac", "yon", "ty"].contains(&word)
        })
}

#[test]
fn the_old_tool_name_check_reads_whole_words() {
    assert!(names_an_old_tool("BASE=\"${TAC_BASE_URL}\""));
    assert!(names_an_old_tool("function Write-TachyonStep {"));
    assert!(names_an_old_tool("run ty --help"));
    assert!(names_an_old_tool("node ../DYCKR/scripts/check.mjs"));
    assert!(!names_an_old_tool("empty=$((24 - filled)) # contact"));
    assert!(!names_an_old_tool("node ../YCKR/scripts/check.mjs"));
}

#[test]
fn only_the_waiting_scripts_hold_an_old_tool_name() -> Result<(), Box<dyn std::error::Error>> {
    let old_names: BTreeSet<String> = script_paths()?
        .into_iter()
        .filter(|path| names_an_old_tool(path))
        .collect();
    let waiting = BTreeSet::from(scripts_waiting_for_a_new_name().map(str::to_owned));
    assert_eq!(
        old_names, waiting,
        "a script file has an old tool name, or a renamed script is still in the waiting list"
    );
    Ok(())
}

fn scripts_waiting_for_a_new_name() -> [&'static str; 2] {
    [
        "scripts/ci/install-fylo.mjs",
        "scripts/ci/install-fylo.test.mjs",
    ]
}

fn script_paths() -> Result<Vec<String>, std::io::Error> {
    let root = repository_root();
    let mut files = all_files(&root.join("scripts"))?;
    files.extend(all_files(&root.join("website/scripts"))?);
    Ok(files
        .iter()
        .filter_map(|path| path.strip_prefix(&root).ok())
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .filter(|path| !path.contains("/fixtures/"))
        .collect())
}

#[test]
fn package_scripts_hold_no_old_tool_name() -> Result<(), Box<dyn std::error::Error>> {
    let package = fs::read_to_string(repository_root().join("package.json"))?;
    let package: serde_json::Value = serde_json::from_str(&package)?;
    let scripts = package["scripts"]
        .as_object()
        .ok_or("package.json has scripts")?;
    let offenders: Vec<String> = scripts
        .iter()
        .map(|(name, command)| without_waiting_scripts(&format!("{name}: {command}")))
        .filter(|script| names_an_old_tool(script))
        .collect();
    assert!(
        offenders.is_empty(),
        "a package.json script holds an old tool name: {offenders:#?}"
    );
    Ok(())
}

fn without_waiting_scripts(line: &str) -> String {
    scripts_waiting_for_a_new_name()
        .iter()
        .fold(line.to_owned(), |rest, path| rest.replace(path, ""))
}

#[test]
fn workflow_job_and_step_names_hold_no_old_tool_name() -> Result<(), Box<dyn std::error::Error>> {
    let folder = repository_root().join(".github/workflows");
    let mut offenders = Vec::new();
    for file in workflow_file_names()? {
        let workflow = fs::read_to_string(folder.join(&file))?;
        offenders.extend(
            workflow
                .lines()
                .map(|line| line.trim().trim_start_matches("- "))
                .filter(|line| line.starts_with("name:") && names_an_old_tool(line))
                .map(|line| format!("{file}: {line}")),
        );
    }
    assert!(
        offenders.is_empty(),
        "a workflow job or step name holds an old tool name: {offenders:#?}"
    );
    Ok(())
}

#[test]
fn the_snippet_job_runs_the_release_build_of_kwyckr() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    let release_build = fs::read_to_string(root.join("scripts/release/build-artifact.sh"))?;
    let build = "build --release --locked -p kwyckr-cli --bin kwyckr";

    assert!(workflow.contains(&format!(
        "cargo {build}\n          node scripts/ci/install-kyckr.mjs"
    )));
    assert!(workflow.contains("run: node website/scripts/verify-snippets.mjs"));
    assert!(workflow.contains("KWYCKR_BIN: ${{ github.workspace }}/target/release/kwyckr\n"));
    assert!(release_build.contains(build));
    Ok(())
}

#[test]
fn ci_tests_the_default_feature_set_that_releases_build() -> Result<(), Box<dyn std::error::Error>>
{
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;

    assert!(
        workflow
            .contains("run: cargo nextest run --workspace --all-targets --locked --no-tests=fail")
    );
    assert!(
        workflow.contains("run: cargo clippy --workspace --all-targets --locked -- -D warnings")
    );
    assert!(workflow.contains(
        "if: runner.os == 'Linux'\n        run: cargo nextest run --workspace --all-targets --all-features --locked --no-tests=fail"
    ));
    Ok(())
}

#[test]
fn foundation_document_links_resolve_locally() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let mut documents = collect_files(&root.join("docs"), "md")?;
    documents.push(root.join("CLAUDE.md"));
    documents.push(root.join("CONTEXT.md"));
    documents.push(root.join("CONTRIBUTING.md"));
    documents.push(root.join("GOVERNANCE.md"));
    documents.push(root.join("SECURITY.md"));
    documents.push(root.join("SUPPORT.md"));

    for document in documents {
        let contents = fs::read_to_string(&document)?;
        let parent = document.parent().unwrap_or(&root);
        for target in relative_markdown_links(&contents) {
            let path = target.split('#').next().unwrap_or_default();
            assert!(
                parent.join(path).exists(),
                "{} links to missing path {target}",
                document.display()
            );
        }
    }

    Ok(())
}

#[test]
fn exact_toolchain_is_consistent_across_repository_controls()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let toolchain = fs::read_to_string(root.join("rust-toolchain.toml"))?;
    let workspace = fs::read_to_string(root.join("Cargo.toml"))?;
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;

    assert!(toolchain.contains("channel = \"1.97.1\""));
    assert!(workspace.contains("rust-version = \"1.97.1\""));
    assert!(workflow.contains("RUST_TOOLCHAIN: \"1.97.1\""));
    assert!(workflow.contains("rustup toolchain install 1.97.1"));
    Ok(())
}

#[test]
fn github_ci_runs_only_for_develop_or_release_into_main() -> Result<(), Box<dyn std::error::Error>>
{
    let root = repository_root();
    let guard = "if: github.event_name != 'pull_request' || github.head_ref == 'develop' || startsWith(github.head_ref, 'release/')";
    for name in ["rust-ci.yml", "ruby-runtime.yml"] {
        let workflow = fs::read_to_string(root.join(".github/workflows").join(name))?;
        assert!(
            workflow.contains("pull_request:\n    branches: [main]"),
            "{name}"
        );
        assert!(
            !workflow.contains("\n  push:"),
            "{name} must not run on pushes"
        );
        let jobs = workflow.split("\njobs:\n").nth(1).unwrap_or_default();
        let lines: Vec<&str> = jobs.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let is_job = line.len() > 3
                && line.starts_with("  ")
                && !line.starts_with("   ")
                && line.ends_with(':');
            if is_job {
                let next = lines.get(index + 1).map(|next| next.trim());
                let job = line.trim().trim_end_matches(':');
                let selected = format!(
                    "if: (github.event_name != 'pull_request' || github.head_ref == 'develop' || startsWith(github.head_ref, 'release/')) && (!inputs.jobs || contains(format(',{{0}},', inputs.jobs), ',{job},'))"
                );
                let same_repository = format!(
                    "if: (github.event_name != 'pull_request' || ((github.head_ref == 'develop' || startsWith(github.head_ref, 'release/')) && github.event.pull_request.head.repo.full_name == github.repository)) && (!inputs.jobs || contains(format(',{{0}},', inputs.jobs), ',{job},'))"
                );
                assert!(
                    [
                        Some(guard),
                        Some(selected.as_str()),
                        Some(same_repository.as_str())
                    ]
                    .contains(&next),
                    "{name}: job {line} must run only for develop or release branches into main"
                );
            }
        }
    }
    let fuzz = fs::read_to_string(root.join(".github/workflows/fuzz-scheduled.yml"))?;
    assert!(
        !fuzz.contains("schedule:"),
        "fuzzing runs on demand, not on a schedule"
    );
    Ok(())
}

#[test]
fn self_hosted_runners_serve_only_opted_in_branch_pushes_and_dispatches()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    let guard = "(github.event_name == 'push' || github.event_name == 'workflow_dispatch') && startsWith(github.ref, 'refs/heads/') && vars.TACHYON_SELF_HOSTED == 'true'";
    let hosted_fallbacks = [
        "|| 'ubuntu-24.04' }}",
        "|| 'macos-15' }}",
        "|| 'windows-2025' }}",
        "|| matrix.os }}",
    ];

    let runner_lines = workflow
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("runs-on:"))
        .collect::<Vec<_>>();
    assert!(!runner_lines.is_empty());
    for line in runner_lines {
        assert!(
            line.contains(guard),
            "every Rust CI job chooses a self-hosted runner only behind `{guard}`: {line}"
        );
        assert!(
            hosted_fallbacks
                .iter()
                .any(|fallback| line.ends_with(fallback)),
            "every Rust CI job falls back to a GitHub-hosted runner: {line}"
        );
    }

    for line in workflow
        .lines()
        .map(str::trim_start)
        .filter(|line| line.contains("self-hosted"))
    {
        let guarded_choice = line.starts_with("runs-on:") && line.contains(guard);
        let matrix_labels = line.starts_with("self_hosted_labels: '[\"self-hosted\",\"tachyon\",");
        assert!(
            guarded_choice || matrix_labels,
            "self-hosted labels appear only in guarded runner choices and matrix label entries: {line}"
        );
    }
    assert!(workflow.contains("vars.TACHYON_SELF_HOSTED_ANDROID == 'true'"));
    assert!(!workflow.contains("pull_request_target"));

    for other in collect_files(&root.join(".github/workflows"), "yml")? {
        if other.ends_with("rust-ci.yml") {
            continue;
        }
        let contents = fs::read_to_string(&other)?;
        assert!(
            !contents.contains("self-hosted"),
            "{} must stay on GitHub-hosted runners",
            other.display()
        );
    }
    Ok(())
}

fn function_bodies(source: &str) -> Vec<(String, String)> {
    let mut bodies: Vec<(String, String)> = Vec::new();
    for line in source.lines() {
        let signature = line
            .strip_prefix("    ")
            .filter(|rest| !rest.starts_with(' '))
            .and_then(|rest| rest.split_once("fn "))
            .map(|(_, rest)| rest.split(['(', '<']).next().unwrap_or("").to_owned());
        match (signature, bodies.last_mut()) {
            (Some(name), _) => bodies.push((name, format!("{line}\n"))),
            (None, Some((_, body))) => {
                body.push_str(line);
                body.push('\n');
            }
            (None, None) => {}
        }
    }
    bodies
}

#[test]
fn the_published_api_reference_shows_only_what_the_route_guard_allows_anonymously()
-> Result<(), Box<dyn std::error::Error>> {
    let compiler = repository_root().join("crates/kwyckr/src/compiler");
    let reference = fs::read_to_string(compiler.join("api_reference.rs"))?;
    let site_build = fs::read_to_string(compiler.join("site_build.rs"))?;
    let published = function_bodies(&reference)
        .into_iter()
        .find(|(name, _)| name == "published_files")
        .map(|(_, body)| body)
        .ok_or("api_reference.rs no longer has `published_files`")?;
    assert!(
        published.contains("Self::controller_routes(graph, Self::shown_without_sign_in"),
        "`published_files` must list routes through `Self::shown_without_sign_in`"
    );
    let shown = function_bodies(&reference)
        .into_iter()
        .find(|(name, _)| name == "shown_without_sign_in")
        .map(|(_, body)| body)
        .ok_or("api_reference.rs no longer has `shown_without_sign_in`")?;
    let rule: Vec<&str> = shown.lines().skip(1).take(2).map(str::trim).collect();
    assert_eq!(
        rule,
        ["*access == RouteAccess::Public", "}"],
        "`shown_without_sign_in` must allow exactly the public routes"
    );
    let contract_callers: Vec<String> = function_bodies(&site_build)
        .into_iter()
        .filter(|(_, body)| body.contains("ApiReference::contract("))
        .map(|(name, body)| (name, body.contains("ApiBaselineCheck::verify(")))
        .filter(|(_, verifies)| !verifies)
        .map(|(name, _)| name)
        .collect();
    assert!(
        contract_callers.is_empty(),
        "site_build.rs uses the full API contract outside the baseline check in {contract_callers:?}"
    );
    Ok(())
}

#[test]
fn ci_runs_the_browser_gates_that_exist() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;

    for step in [
        "bun run test:authored-node-browser",
        "bun run test:svg-namespace-browser",
        "bun run test:component-scope-browser",
        "bun run test:logic-controls-browser",
        "bun run test:scaffold-browser",
        "node website/scripts/build-styles.mjs --check",
        "node website/scripts/language-coverage.mjs --strict",
        "node website/scripts/check-responsive.mjs",
        "node website/scripts/check-migration.mjs",
        "node scripts/ignored-browser-gates.mjs --groups=dotnet,kotlin,java",
        "KWYCKR_TEST_KOTLIN_WEB_REQUIRE_TOOLCHAINS: \"1\"",
        "KWYCKR_TEST_BROWSER_REQUIRE_TOOLCHAINS: \"1\"",
        "run: bun run test:${{ matrix.gate }}",
    ] {
        assert!(workflow.contains(step), "CI does not run `{step}`");
    }
    let package: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("package.json"))?)?;
    let scripts = package["scripts"].as_object().cloned().unwrap_or_default();
    let unrun = scripts
        .keys()
        .filter(|name| name.ends_with("-browser"))
        .filter(|name| {
            let step = format!("bun run {name}");
            let gate = format!("          - {}\n", name.trim_start_matches("test:"));
            [workflow.contains(&step), workflow.contains(&gate)] == [false, false]
        })
        .collect::<Vec<_>>();
    assert!(
        unrun.is_empty(),
        "CI runs no step or browser-languages gate for {unrun:?}"
    );
    Ok(())
}

#[test]
fn completed_phase_acceptance_is_enforced_by_ci_and_documentation()
-> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let workflow = fs::read_to_string(root.join(".github/workflows/rust-ci.yml"))?;
    let plan = fs::read_to_string(root.join("docs/PROJECT_PLAN.md"))?;
    let version = fs::read_to_string(root.join("VERSION"))?;

    assert!(workflow.contains("Run unit and Phase 4 real-process acceptance tests"));
    assert!(workflow.contains("actions/setup-node@820762786026740c76f36085b0efc47a31fe5020"));
    assert!(workflow.contains("node-version: 24.22.2"));
    assert!(workflow.contains("actions/setup-python@5fda3b95a4ea91299a34e894583c3862153e4b97"));
    assert!(workflow.contains("python-version: 3.14.6"));
    assert!(workflow.contains("ruby/setup-ruby@14594264cd68ce8a2345dd349bc3d138a4ef85c8"));
    assert!(workflow.contains("ruby-version: \"4.0.6\""));
    assert!(
        workflow.contains("cargo run --release --locked -p kwyckr-cli --bin kwyckr -- --version")
    );
    assert!(workflow.contains("--fail-under-lines 80"));
    assert!(workflow.contains("--fail-under-functions 80"));
    assert!(workflow.contains("--fail-under-regions 80"));
    assert!(
        workflow
            .contains("--ignore-filename-regex 'crates/kwyckr/src/native/(compiler|macos)\\.rs'")
    );
    assert!(workflow.contains("Phase 3 Chromium component and service behavior"));
    assert!(workflow.contains("bun run test:phase3-browser"));
    assert!(workflow.contains("Phase 4 macOS native and mobile-web parity"));
    assert!(workflow.contains("bun run test:phase4-macos"));
    assert!(plan.contains("## Phase 3: Tac View Semantics"));
    assert!(plan.contains("## Phase 4: Native Vertical Slice"));
    assert!(plan.matches("Status: complete on 2026-07-26").count() >= 4);
    assert_eq!(version.trim(), "26.46.02");
    assert_eq!(version.trim(), yckr_contracts::PRODUCT_VERSION);
    Ok(())
}

#[test]
fn native_host_code_holds_no_old_shared_name() -> Result<(), Box<dyn std::error::Error>> {
    let root = repository_root();
    let kept = BTreeSet::from([
        "tachyon_browser_apis",
        "tachyon_companion",
        "libtachyon_companion",
        "tachyon_permission_",
        "tachyon_permission_geolocation",
        "tachyon_permission_notifications",
    ]);
    let prefixes = ["tachyon_", "TACHYON_", "libtachyon_", "TAC_", "__TAC_YON_"];
    let mut found = Vec::new();
    for folder in [
        "crates/kwyckr/src/native",
        "crates/kwyckr/tests/fixtures/native",
        "scripts/linux",
        "scripts/windows",
    ] {
        let paths = all_files(&root.join(folder))?;
        let texts = TextFiles::read_lossy(&paths)?;
        for (path, contents) in paths.iter().zip(&texts) {
            let names = old_setting_names(contents, &prefixes, &kept);
            found.extend(names.map(|name| format!("{}: {name}", path.display())));
        }
    }
    assert!(
        found.is_empty(),
        "shared native names start with kwyckr_ or KWYCKR_: {found:#?}"
    );
    Ok(())
}

#[test]
fn the_script_runtime_setting_has_no_old_tool_name() -> Result<(), Box<dyn std::error::Error>> {
    let found = old_names_in_code_and_guides("TAC_JAVASCRIPT_RUNTIME")?;
    assert!(
        found.is_empty(),
        "toolchains.javascriptRuntime names the program: {found:#?}"
    );
    Ok(())
}

#[test]
fn native_codes_have_no_old_tool_name() -> Result<(), Box<dyn std::error::Error>> {
    let found = old_names_in_code_and_guides("TY_NATIVE_")?;
    assert!(
        found.is_empty(),
        "a native app answers with a NATIVE_ code: {found:#?}"
    );
    Ok(())
}

fn old_names_in_code_and_guides(prefix: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let root = repository_root();
    let code = ["cs", "go", "java", "kt", "lua", "rb", "rs", "swift"];
    let mut paths = collect_files_of(&root.join("crates"), &code)?;
    paths.extend(collect_files_of(&root.join("scripts"), &["mjs"])?);
    paths.extend(collect_files_of(
        &root.join("website/content"),
        &["json", "txt"],
    )?);
    paths.extend(collect_files(&root.join("docs"), "md")?);
    paths.retain(|path| !is_dated_record(path));
    let prefixes = [prefix];
    let kept = BTreeSet::new();
    let texts = TextFiles::read(&paths)?;
    let mut found = Vec::new();
    for (path, contents) in paths.iter().zip(&texts) {
        let names = old_setting_names(contents, &prefixes, &kept);
        found.extend(names.map(|name| format!("{}: {name}", path.display())));
    }
    Ok(found)
}

fn is_name_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}
