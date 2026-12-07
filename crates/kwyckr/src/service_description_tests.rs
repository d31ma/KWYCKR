#![allow(clippy::expect_used)]

use crate::behavior::polyglot::prepare;
use crate::behavior::{ServiceRoles, ServiceRolesExt};
use serde_json::Value;
use std::path::Path;
use yckr_core::prepared::Prepared;

struct DescribedSource {
    extension: &'static str,
    source: &'static str,
    in_program: bool,
}

impl DescribedSource {
    const TEXT: &'static str = "Prices one item and keeps the price";
    const SERVICE_NAME: &'static str = "PriceService";
    const ENVIRONMENT: &'static str = "tac";
    const DESCRIPTION_POLICY: &'static str = "description";
    const BROWSER_SCRIPTS: [&'static str; 2] = ["js", "ts"];
    const CARRIED_IN_PROGRAM: [&'static str; 3] = ["js", "ts", "dart"];
    const DART_EXTENSION: &'static str = "dart";

    const JAVASCRIPT: Self = Self {
        extension: "js",
        source: "@Description(\"Prices one item and keeps the price\")\n@Service\nexport default class PriceService {\n  async price(sku) { return sku; }\n}\n",
        in_program: true,
    };
    const TYPESCRIPT: Self = Self {
        extension: "ts",
        source: "@Description(\"Prices one item and keeps the price\")\n@Service\nexport default class PriceService {\n  async price(sku: string) { return sku; }\n}\n",
        in_program: true,
    };
    const DART: Self = Self {
        extension: "dart",
        source: "@Description(\"Prices one item and keeps the price\")\n@Service\nclass PriceService {\n  int reads = 0;\n\n  Future<Object?> price(String sku) async {\n    return sku;\n  }\n}\n",
        in_program: true,
    };
    const RUST: Self = Self {
        extension: "rs",
        source: "#[Description(\"Prices one item and keeps the price\")]\n#[Service]\npub struct PriceService {}\nimpl PriceService {\n    pub fn price(&self, sku: BehaviorValue) -> BehaviorResult<BehaviorValue> {\n        Ok(sku)\n    }\n}\n",
        in_program: false,
    };
    const CSHARP: Self = Self {
        extension: "cs",
        source: "[Description(\"Prices one item and keeps the price\")]\n[Service]\npublic sealed class PriceService {\n    public async System.Threading.Tasks.Task<BehaviorJSON> price(BehaviorJSON sku) {\n        await System.Threading.Tasks.Task.CompletedTask;\n        return sku;\n    }\n}\n",
        in_program: true,
    };
    const KOTLIN: Self = Self {
        extension: "kt",
        source: "@Description(\"Prices one item and keeps the price\")\n@Service\nclass PriceService() {\n    fun price(sku: String): Any? {\n        return sku\n    }\n}\n",
        in_program: false,
    };
    const SWIFT: Self = Self {
        extension: "swift",
        source: "@Description(\"Prices one item and keeps the price\")\n@Service\nfinal class PriceService {\n    func price(_ sku: String) async throws -> BehaviorJSON {\n        return .string(sku)\n    }\n}\n",
        in_program: true,
    };
    const GO: Self = Self {
        extension: "go",
        source: "// @Description(\"Prices one item and keeps the price\")\n// @Service\ntype PriceService struct{}\n\nfunc (prices *PriceService) Price(sku BehaviorValue) (BehaviorValue, error) {\n\treturn sku, nil\n}\n",
        in_program: false,
    };
    const RUBY: Self = Self {
        extension: "rb",
        source: "#[Description(\"Prices one item and keeps the price\")]\n#[Service]\nclass PriceService\n  # @param sku [String]\n  # @return [String]\n  def price(sku)\n    sku\n  end\nend\n",
        in_program: true,
    };
    const PYTHON: Self = Self {
        extension: "py",
        source: "@description(\"Prices one item and keeps the price\")\n@service\nclass PriceService:\n    def price(self, sku: str) -> str:\n        return sku\n",
        in_program: true,
    };

    fn path(&self) -> String {
        format!("client/services/{}.{}", Self::SERVICE_NAME, self.extension)
    }

    fn project(&self) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("project");
        let file = root.path().join(self.path());
        std::fs::create_dir_all(file.parent().expect("folder")).expect("folder");
        std::fs::write(&file, self.source).expect("source");
        root
    }

    fn assembled(&self) -> String {
        let root = self.project();
        let path = self.path();
        crate::annotation_modules::assemble(
            root.path(),
            Path::new(&path),
            self.source,
            Self::ENVIRONMENT,
        )
        .unwrap_or_else(|error| panic!("{}: {error:?}", self.extension))
        .unwrap_or_else(|| self.source.to_owned())
    }

    fn native(&self) -> String {
        let assembled = self.assembled();
        if Self::BROWSER_SCRIPTS.contains(&self.extension) {
            return assembled;
        }
        let path = self.path();
        <ServiceRoles as ServiceRolesExt>::read(Path::new(&path), &assembled)
            .unwrap_or_else(|error| panic!("{}: {error:?}", self.extension))
            .source
    }

    fn registered(&self) -> Value {
        let path = self.path();
        let prepared = prepare(Path::new(&path), &self.native(), Self::ENVIRONMENT)
            .unwrap_or_else(|error| panic!("{}: {error:?}", self.extension));
        let Some(Prepared::Annotated(module)) = prepared else {
            panic!("{}: the service has no registration", self.extension);
        };
        let service = module
            .types
            .into_iter()
            .find(|found| found.name == Self::SERVICE_NAME)
            .unwrap_or_else(|| panic!("{}: no PriceService type", self.extension));
        service
            .policies
            .get(Self::DESCRIPTION_POLICY)
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn lowered(&self) -> String {
        let path = self.path();
        crate::behavior::lower(Path::new(&path), &self.native(), Self::ENVIRONMENT)
            .unwrap_or_else(|error| panic!("{}: {error:?}", self.extension))
            .unwrap_or_else(|| panic!("{}: no lowered program", self.extension))
    }

    fn dart_program(&self) -> String {
        let root = self.project();
        let path = self.path();
        crate::tac_dart::prepare(root.path(), Path::new(&path), self.source)
            .unwrap_or_else(|error| panic!("{}: {error:?}", self.extension))
            .source
    }

    fn program(&self) -> String {
        if self.extension == Self::DART_EXTENSION {
            return self.dart_program();
        }
        self.lowered()
    }

    fn registered_text(&self) -> Value {
        if Self::CARRIED_IN_PROGRAM.contains(&self.extension) {
            return self.program_registration();
        }
        self.registered()
    }

    fn program_registration(&self) -> Value {
        let program = self.program().replace("\\\"", "\"");
        let quoted = serde_json::to_string(Self::TEXT).expect("quoted text");
        let pair = format!("\"{}\":{quoted}", Self::DESCRIPTION_POLICY);
        Value::from(program.contains(&pair).then_some(Self::TEXT))
    }

    fn assert_registered(&self) {
        assert_eq!(self.registered_text(), Self::TEXT, "{}", self.extension);
    }

    fn assert_carried(&self) {
        let program = self.program();
        assert_eq!(
            program.matches(Self::TEXT).count(),
            usize::from(self.in_program),
            "{}: {program}",
            self.extension
        );
    }
}

#[test]
fn a_javascript_description_reaches_the_registration() {
    DescribedSource::JAVASCRIPT.assert_registered();
}

#[test]
fn a_typescript_description_reaches_the_registration() {
    DescribedSource::TYPESCRIPT.assert_registered();
}

#[test]
fn a_dart_description_reaches_the_registration() {
    DescribedSource::DART.assert_registered();
}

#[test]
fn a_rust_description_reaches_the_registration() {
    DescribedSource::RUST.assert_registered();
}

#[test]
fn a_csharp_description_reaches_the_registration() {
    DescribedSource::CSHARP.assert_registered();
}

#[test]
fn a_kotlin_description_reaches_the_registration() {
    DescribedSource::KOTLIN.assert_registered();
}

#[test]
fn a_swift_description_reaches_the_registration() {
    DescribedSource::SWIFT.assert_registered();
}

#[test]
fn a_go_description_reaches_the_registration() {
    DescribedSource::GO.assert_registered();
}

#[test]
fn a_ruby_description_reaches_the_registration() {
    DescribedSource::RUBY.assert_registered();
}

#[test]
fn a_python_description_reaches_the_registration() {
    DescribedSource::PYTHON.assert_registered();
}

#[test]
fn a_javascript_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::JAVASCRIPT.assert_carried();
}

#[test]
fn a_typescript_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::TYPESCRIPT.assert_carried();
}

#[test]
fn a_dart_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::DART.assert_carried();
}

#[test]
fn a_rust_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::RUST.assert_carried();
}

#[test]
fn a_csharp_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::CSHARP.assert_carried();
}

#[test]
fn a_kotlin_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::KOTLIN.assert_carried();
}

#[test]
fn a_swift_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::SWIFT.assert_carried();
}

#[test]
fn a_go_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::GO.assert_carried();
}

#[test]
fn a_ruby_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::RUBY.assert_carried();
}

#[test]
fn a_python_description_is_carried_into_the_program_only_when_the_language_keeps_it() {
    DescribedSource::PYTHON.assert_carried();
}
