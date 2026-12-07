#![allow(clippy::expect_used)]

use crate::one_test_per_case::one_test_per_case;
use crate::{
    AppFeature, AppTarget, Choice, ProjectChoices, ProjectDiscovery, RealmChoice, Scaffold,
    TacLanguage, YonLanguage,
};
use std::fs;
use std::path::{Path, PathBuf};

struct StructureCheck;

impl StructureCheck {
    const CHECKED: [u16; 5] = [1310, 1318, 1327, 1363, 1369];
    const UTILITY_CODE: u16 = 1310;
    const LAYER_CODE: u16 = 1369;
    const UTILITY_FOLDER: &'static str = "client/shared/utils/";
    const UTILITY_NEED: &'static str = "is a utility, and it names";
    const APP_NAME: &'static str = "Structure";
    const APP_FOLDER: &'static str = "app";
    const INVALID: [(u16, &'static str, &'static str); 13] = [
        (
            1363,
            "client/services/billing/BillingThing.ts",
            "export default class BillingThing {\n  total: number = 0\n}\n",
        ),
        (
            1363,
            "client/stores/cart/CartThing.js",
            "export default class CartThing {\n  _total = 0\n}\n",
        ),
        (
            1363,
            "client/remotes/api/ApiThing.dart",
            "class ApiThing {\n  final int _total = 0;\n}\n",
        ),
        (
            1363,
            "client/delegates/text/text_thing.rs",
            "pub struct TextThing {\n    total: i32,\n}\n",
        ),
        (
            1363,
            "server/converters/money/MoneyThing.py",
            "class MoneyThing:\n    def _total(self) -> int:\n        return 0\n",
        ),
        (
            1363,
            "server/setups/boot/BootThing.go",
            "type BootThing struct {\n\ttotal int\n}\n",
        ),
        (
            1363,
            "server/entities/user/UserThing.kt",
            "class UserThing {\n    private val total: Int = 0\n}\n",
        ),
        (
            1363,
            "server/controllers/admin/AdminThing.cs",
            "public class AdminThing\n{\n    private int total = 0;\n}\n",
        ),
        (
            1310,
            "server/services/mail/Mail.rb",
            "#[Service]\nclass Mail\n  # @return [Integer]\n  def _total\n    0\n  end\nend\n",
        ),
        (
            1310,
            "server/delegates/format/FormatDelegate.lua",
            "-- @Delegate\nFormatterDelegate = {}\nFormatterDelegate.__index = FormatterDelegate\n\nfunction FormatterDelegate:_total()\n  return 0\nend\n",
        ),
        (
            1310,
            "server/services/pair/PairService.java",
            "@Service\npublic class PairService {\n    private int total = 0;\n}\nclass Extra {\n    private int total = 0;\n}\n",
        ),
        (
            1369,
            "client/services/link/LinkService.js",
            "import { HomeController } from '../../../server/controllers/HomeController.js'\n@Service\nexport default class LinkService {\n  _home = String(HomeController)\n}\n",
        ),
        (
            1327,
            "server/utils/LabelUtils.ts",
            "export default class LabelUtils {\n  static label(home: HomeController): string {\n    return String(home)\n  }\n}\n",
        ),
    ];
    const PLAIN_FILES: [(&'static str, &'static str); 7] = [
        (
            "server/models/billing/Invoice.ts",
            "export interface Invoice {\n  total: number\n}\n",
        ),
        (
            "client/models/cart/CartLine.ts",
            "export interface CartLine {\n  quantity: number\n}\n",
        ),
        (
            "client/shared/utils/text/TextUtils.ts",
            "export default class TextUtils {\n  static trim(value: string): string {\n    return value.trim()\n  }\n}\n",
        ),
        (
            "server/utils/TimeUtils.py",
            "class TimeUtils:\n    @staticmethod\n    def seconds(value: int) -> str:\n        return str(value)\n",
        ),
        (
            "server/commands/ReportCommand.js",
            "export default class ReportCommand {\n  run() { return 1 }\n}\n",
        ),
        (
            "client/shared/scripts/ThemeDefault.js",
            "document.documentElement.dataset.theme = 'light'\n",
        ),
        (
            "client/shared/assets/chart/chart.min.js",
            "var chart=function(){return 1};\n",
        ),
    ];
    const NATIVE_RUST_FILES: [(&'static str, &'static str); 5] = [
        (
            "client/services/native/sessions/SessionReaderService.rs",
            "#[Service]\nstruct SessionReaderService {\n    label: String,\n}\n\nimpl SessionReaderService {\n    fn new() -> Self {\n        Self { label: TimeFormatUtils::seconds(3) }\n    }\n\n    fn refresh(&mut self) {\n        self.label = TimeFormatUtils::seconds(4);\n    }\n}\n",
        ),
        (
            "client/shared/utils/time/time_format_utils.rs",
            "pub struct TimeFormatUtils;\n\nimpl TimeFormatUtils {\n    pub fn seconds(count: u64) -> String {\n        format!(\"{count} s\")\n    }\n}\n",
        ),
        (
            "client/services/browser/ObservatoryService.js",
            "@Service\nexport default class ObservatoryService {\n  _title = ChartDataUtils.title('Observatory')\n}\n",
        ),
        (
            "client/shared/utils/ChartDataUtils.js",
            "export default class ChartDataUtils {\n  /** @param {string} name @returns {string} */\n  static title(name) {\n    return name.trim()\n  }\n}\n",
        ),
        (
            "client/models/TaskRecord.ts",
            "export interface TaskRecord {\n  name: string\n  seconds: number\n}\n",
        ),
    ];

    fn write(root: &Path, name: &str, text: &str) {
        let path = root.join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("directories");
        fs::write(path, text).expect("source");
    }

    fn write_all(root: &Path, files: &[(&str, &str)]) {
        for (path, source) in files {
            Self::write(root, path, source);
        }
    }

    fn scaffolded(choices: &ProjectChoices) -> (tempfile::TempDir, PathBuf) {
        let workspace = tempfile::tempdir().expect("workspace");
        let root = workspace.path().join(Self::APP_FOLDER);
        Scaffold::create_with(&root, Some(Self::APP_NAME), choices).expect("scaffold");
        (workspace, root)
    }

    fn choices(realm: RealmChoice, tac: &[TacLanguage], yon: &[YonLanguage]) -> ProjectChoices {
        ProjectChoices {
            realm,
            tac: tac.to_vec(),
            yon: yon.to_vec(),
            targets: vec![AppTarget::Web],
            features: Vec::new(),
        }
    }

    fn problems(root: &Path) -> Vec<(u16, String, String)> {
        ProjectDiscovery::discover(root)
            .map_or_else(|failure| Self::listed(&failure), |_| Vec::new())
    }

    fn listed(failure: &crate::Failure) -> Vec<(u16, String, String)> {
        failure
            .diagnostics()
            .iter()
            .map(|found| {
                let file = found
                    .spans
                    .first()
                    .map(|span| span.file.clone())
                    .unwrap_or_default();
                (found.code.number(), file, found.message.clone())
            })
            .collect()
    }

    fn structure_problems(root: &Path) -> Vec<(u16, String, String)> {
        Self::problems(root)
            .into_iter()
            .filter(|(code, _, _)| Self::CHECKED.contains(code))
            .collect()
    }

    fn missing(found: &[(u16, String, String)]) -> Vec<(u16, &'static str)> {
        Self::INVALID
            .iter()
            .filter(|(code, path, _)| {
                !found
                    .iter()
                    .any(|(found_code, file, _)| found_code == code && file == path)
            })
            .map(|(code, path, _)| (*code, *path))
            .collect()
    }

    fn is_new_refusal((code, file, message): &(u16, String, String)) -> bool {
        let utility_scope = file.starts_with(Self::UTILITY_FOLDER) && *code != Self::UTILITY_CODE;
        let utility_need = message.contains(Self::UTILITY_NEED);
        [*code == Self::LAYER_CODE, utility_scope, utility_need].contains(&true)
    }

    fn fixture_projects() -> Vec<PathBuf> {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let roots = [
            crates.join("kwyckr/tests/fixtures"),
            crates.join("../scripts/fixtures"),
        ];
        roots
            .iter()
            .flat_map(|root| fs::read_dir(root).expect("fixtures"))
            .map(|entry| entry.expect("fixture").path())
            .filter(|path| path.is_dir())
            .collect()
    }

    fn new_refusals(projects: &[PathBuf]) -> Vec<(PathBuf, (u16, String, String))> {
        projects
            .iter()
            .flat_map(|project| {
                Self::problems(project)
                    .into_iter()
                    .filter(Self::is_new_refusal)
                    .map(|found| (project.clone(), found))
            })
            .collect()
    }

    fn tac_language(flag: &str) -> TacLanguage {
        TacLanguage::named(flag).expect("a Tac language")
    }

    fn yon_language(flag: &str) -> YonLanguage {
        YonLanguage::named(flag).expect("a Yon language")
    }
}

#[test]
fn every_init_language_and_feature_passes_the_structure_validation() {
    let mut every = StructureCheck::choices(RealmChoice::Both, TacLanguage::ALL, YonLanguage::ALL);
    every.features = AppFeature::ALL.to_vec();
    let (_workspace, root) = StructureCheck::scaffolded(&every);
    let found = StructureCheck::problems(&root);
    assert!(found.is_empty(), "{found:#?}");
}

fn assert_the_tac_language_alone_passes(flag: &str) {
    let language = StructureCheck::tac_language(flag);
    let picked = StructureCheck::choices(RealmChoice::Client, &[language], &[]);
    let (_workspace, root) = StructureCheck::scaffolded(&picked);
    let found = StructureCheck::problems(&root);
    assert!(found.is_empty(), "{flag}: {found:#?}");
}

one_test_per_case!(
    each_tac_language_alone_passes_the_structure_validation,
    assert_the_tac_language_alone_passes,
    all TacLanguage::ALL.iter().map(|language| language.flag_name()),
    [
        javascript => "js",
        typescript => "ts",
        dart => "dart",
        rust => "rs",
        csharp => "cs",
        fsharp => "fs",
        go => "go",
        ruby => "rb",
        lua => "lua",
        cpp => "cpp",
        swift => "swift",
        kotlin => "kt",
        java => "java",
        python => "py",
    ]
);

fn assert_the_yon_language_alone_passes(flag: &str) {
    let language = StructureCheck::yon_language(flag);
    let picked = StructureCheck::choices(RealmChoice::Server, &[], &[language]);
    let (_workspace, root) = StructureCheck::scaffolded(&picked);
    let found = StructureCheck::problems(&root);
    assert!(found.is_empty(), "{flag}: {found:#?}");
}

one_test_per_case!(
    each_yon_language_alone_passes_the_structure_validation,
    assert_the_yon_language_alone_passes,
    all YonLanguage::ALL.iter().map(|language| language.flag_name()),
    [
        javascript => "js",
        typescript => "ts",
        python => "py",
        go => "go",
        java => "java",
        groovy => "groovy",
        kotlin => "kt",
        csharp => "cs",
        fsharp => "fs",
        php => "php",
        ruby => "rb",
        lua => "lua",
        rust => "rs",
        dart => "dart",
        cpp => "cpp",
    ]
);

#[test]
fn one_run_reports_every_structure_problem_in_nested_role_folders_and_languages() {
    let (_workspace, root) = StructureCheck::scaffolded(&ProjectChoices::defaults());
    let invalid: Vec<(&str, &str)> = StructureCheck::INVALID
        .iter()
        .map(|(_, path, source)| (*path, *source))
        .collect();
    StructureCheck::write_all(&root, &invalid);
    let found = StructureCheck::structure_problems(&root);
    let missing = StructureCheck::missing(&found);
    assert!(missing.is_empty(), "missing {missing:?} in {found:#?}");
}

#[test]
fn models_utilities_tests_assets_and_folders_without_a_role_need_no_marker() {
    let (_workspace, root) = StructureCheck::scaffolded(&ProjectChoices::defaults());
    StructureCheck::write_all(&root, &StructureCheck::PLAIN_FILES);
    let found = StructureCheck::structure_problems(&root);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_website_passes_the_structure_validation() {
    let website = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../website");
    let found = StructureCheck::problems(&website);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_new_refusals_find_nothing_in_the_test_fixtures() {
    let projects = StructureCheck::fixture_projects();
    let found = StructureCheck::new_refusals(&projects);
    assert!(!projects.is_empty());
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_tac_app_with_nested_native_rust_services_and_shared_utilities_passes_unchanged() {
    let picked = StructureCheck::choices(
        RealmChoice::Client,
        &[TacLanguage::JavaScript, TacLanguage::Rust],
        &[],
    );
    let (_workspace, root) = StructureCheck::scaffolded(&picked);
    StructureCheck::write_all(&root, &StructureCheck::NATIVE_RUST_FILES);
    let found = StructureCheck::problems(&root);
    assert!(found.is_empty(), "{found:#?}");
}
