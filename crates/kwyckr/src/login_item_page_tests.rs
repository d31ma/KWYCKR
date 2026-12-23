#![allow(clippy::expect_used)]

use crate::{BuildOptions, Failure, WebCompiler};

struct LoginItemPage;

impl LoginItemPage {
    const PAGE: (&'static str, &'static str) = ("client/pages/view.html", "<start-panel />");
    const PANEL: (&'static str, &'static str) = (
        "client/components/start/panel/view.html",
        "<button @click=\"startup.add()\">Start at login</button>",
    );

    const BUILT_SERVICE: &str = ".tachyon/services/StartupService.js";
    const RESOURCE: &str = r#""resources":[{"field":"loginItem","name":"loginItem"}]"#;

    fn built((path, source): (&str, &str)) -> Result<String, Failure> {
        let root = tempfile::tempdir().expect("project");
        for (relative, text) in [Self::PAGE, Self::PANEL, (path, source)] {
            let file = root.path().join(relative);
            std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
            std::fs::write(file, text).expect("source");
        }
        let built = WebCompiler::build(root.path(), &BuildOptions::default())?;
        let service = built.output_directory().join(Self::BUILT_SERVICE);
        Ok(std::fs::read_to_string(service).expect("built service"))
    }
}

#[test]
fn a_javascript_service_receives_the_login_item() {
    let built = LoginItemPage::built((
        "client/services/StartupService.js",
        "@Service\nexport default class StartupService {\n  /** @type {TacLoginItem} */\n  @Needs\n  loginItem;\n\n  /** @returns {Promise<string>} */\n  async add() {\n    return this.loginItem.register();\n  }\n}\n",
    ))
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(built.contains(LoginItemPage::RESOURCE), "{built}");
}

struct LoginItemRefusals;

impl LoginItemRefusals {
    const NEEDS: [(&'static str, &'static str, &'static str); 8] = [
        (
            "Dart",
            "client/services/StartupService.dart",
            "@Service()\nclass StartupService {\n  @Needs()\n  final LoginItem loginItem;\n}\n",
        ),
        (
            "Ruby",
            "client/services/StartupService.rb",
            "#[Service]\nclass StartupService\n  #[Needs]\n  # @return [LoginItem]\n  attr_reader :login_item\nend\n",
        ),
        (
            "Python",
            "client/services/StartupService.py",
            "@service\nclass StartupService:\n    login_item: Annotated[LoginItem, Needs]\n",
        ),
        (
            "F#",
            "client/services/StartupService.fs",
            "[<Service>]\ntype StartupService() =\n    [<Needs>]\n    member val Item : LoginItem = Unchecked.defaultof<LoginItem> with get, set\n",
        ),
        (
            "C++",
            "client/services/StartupService.hpp",
            "class [[Service]] StartupService {\npublic:\n    [[Needs]] LoginItem& item;\n\n    int count() { return 1; }\n};\n",
        ),
        (
            "Java",
            "client/services/StartupService.java",
            "@Service\npublic class StartupService {\n    @Needs\n    private final LoginItem item;\n    public String add() { return \"added\"; }\n}\n",
        ),
        (
            "Go",
            "client/services/StartupService.go",
            "// @Service\ntype StartupService struct {\n\t// @Needs\n\titem LoginItem\n}\n",
        ),
        (
            "Lua",
            "client/services/StartupService.lua",
            "-- @Service\n---@class StartupService\nStartupService = {\n  -- @Needs\n  ---@type LoginItem\n  item = nil,\n}\n",
        ),
    ];
    const NEEDS_ALL: [(&'static str, &'static str, &'static str); 8] = [
        (
            "Dart",
            "client/services/StartupService.dart",
            "@Service()\n@NeedsAll()\nclass StartupService {\n  final LoginItem loginItem;\n}\n",
        ),
        (
            "Ruby",
            "client/services/StartupService.rb",
            "#[Service]\n#[NeedsAll]\nclass StartupService\n  # @return [LoginItem]\n  attr_reader :login_item\nend\n",
        ),
        (
            "Python",
            "client/services/StartupService.py",
            "@service\n@needs_all\nclass StartupService:\n    login_item: LoginItem\n",
        ),
        (
            "F#",
            "client/services/StartupService.fs",
            "[<Service>]\n[<NeedsAll>]\ntype StartupService(loginItem: LoginItem) =\n    member this.Title : string = \"Files\"\n",
        ),
        (
            "C++",
            "client/services/StartupService.hpp",
            "class [[Service]] [[NeedsAll]] StartupService {\npublic:\n    LoginItem& item;\n\n    int count() { return 1; }\n};\n",
        ),
        (
            "Java",
            "client/services/StartupService.java",
            "@Service\n@NeedsAll\npublic class StartupService {\n    private final LoginItem item;\n    public String add() { return \"added\"; }\n}\n",
        ),
        (
            "Go",
            "client/services/StartupService.go",
            "// @Service\n// @NeedsAll\ntype StartupService struct {\n\tItem LoginItem\n}\n",
        ),
        (
            "Lua",
            "client/services/StartupService.lua",
            "-- @Service\n-- @NeedsAll\n---@class StartupService\nStartupService = {\n  ---@type LoginItem\n  item = nil,\n}\n",
        ),
    ];

    fn assert_every_language_answers(cases: &[(&str, &str, &str)]) {
        let wrong: Vec<String> = cases
            .iter()
            .filter_map(|(language, path, source)| Self::difference(language, path, source))
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn difference(language: &str, path: &str, source: &str) -> Option<String> {
        let answer = LoginItemPage::built((path, source)).map_or_else(
            |failure| Self::answer(&failure, source),
            |_| String::from("built"),
        );
        let expected = format!(
            "1407 {path} `LoginItem` StartupService needs a LoginItem, but {language} services have no LoginItem provider, so the page could never fill that field."
        );
        (answer != expected).then(|| format!("{language}: {answer}"))
    }

    fn answer(failure: &Failure, source: &str) -> String {
        let diagnostic = &failure.diagnostics()[0];
        let place = diagnostic
            .spans
            .first()
            .map(|span| {
                let start = usize::try_from(span.start).expect("start");
                let end = usize::try_from(span.end).expect("end");
                let text = source.get(start..end).unwrap_or_default();
                format!("{} `{text}`", span.file)
            })
            .unwrap_or_default();
        format!(
            "{} {place} {}",
            diagnostic.code.number(),
            diagnostic.message
        )
    }
}

#[test]
fn every_language_without_the_login_item_refuses_a_needs_field_the_same_way() {
    LoginItemRefusals::assert_every_language_answers(&LoginItemRefusals::NEEDS);
}

#[test]
fn every_language_without_the_login_item_refuses_a_needs_all_field_the_same_way() {
    LoginItemRefusals::assert_every_language_answers(&LoginItemRefusals::NEEDS_ALL);
}

#[test]
fn an_application_model_named_login_item_is_not_the_capability() {
    let root = tempfile::tempdir().expect("project");
    for (relative, text) in [
        (
            "client/models/LoginItem.rb",
            "# @!attribute [r] label\n#   @return [String]\nLoginItem = Data.define(:label)\n",
        ),
        LoginItemPage::PAGE,
        (
            "client/components/start/panel/view.html",
            "<p>{startup.title}</p>",
        ),
        (
            "client/services/StartupService.rb",
            "#[Service]\n#[NeedsAll]\nclass StartupService\n  # @return [LoginItem]\n  attr_reader :login_item\nend\n",
        ),
    ] {
        let file = root.path().join(relative);
        std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
        std::fs::write(file, text).expect("source");
    }
    let failure = WebCompiler::build(root.path(), &BuildOptions::default())
        .expect_err("the page never passes the model");
    assert!(
        failure.diagnostics()[0]
            .message
            .starts_with("StartupService needs `loginItem`; pass :loginItem="),
        "{failure}"
    );
}
