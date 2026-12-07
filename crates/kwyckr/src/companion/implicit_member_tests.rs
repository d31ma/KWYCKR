#![allow(clippy::expect_used)]

use super::owner_table;
use crate::one_test_per_case::one_test_per_case;
use crate::template::RequiredFields;
use std::collections::BTreeSet;
use std::path::Path;
use yckr_core::companion_language::CompanionLanguage;

struct ImplicitMembers;

impl ImplicitMembers {
    const CLASS: &'static str = "CounterService";
    const INJECTABLE: &'static str = "LedgerStore";
    const BARE_UPDATE: &'static str = "count +=";
    const COUNT: &'static str = "count";
    const INCREMENT: &'static str = "increment";
    const NO_EXTRA: &'static str = "";
    const ALL: [(&'static str, &'static str, &'static str); 3] = [
        (
            "cs",
            "[Service]\n[NeedsAll]\nclass CounterService {\n [Needs]\n private readonly LedgerStore _ledgerStore;\n public int count = 0;\n public void increment() { count += _ledgerStore.amount; }\n}\n",
            "this",
        ),
        (
            "kt",
            "@Service\n@NeedsAll\nclass CounterService {\n lateinit var ledgerStore: LedgerStore\n var count: Int = 0\n fun increment() { count += ledgerStore.amount }\n}\n",
            "this",
        ),
        (
            "swift",
            "@Service\n@NeedsAll\nclass CounterService {\n var ledgerStore: LedgerStore\n var count: Int = 0\n func increment() { count += ledgerStore.amount }\n}\n",
            "self",
        ),
    ];

    fn language(extension: &str) -> CompanionLanguage {
        match extension {
            "cs" => CompanionLanguage::CSharp,
            "kt" => CompanionLanguage::Kotlin,
            _ => CompanionLanguage::Swift,
        }
    }

    fn table(extension: &str, source: &str) -> String {
        let relative = format!("client/services/{}.{extension}", Self::CLASS);
        let injectable = BTreeSet::from([String::from(Self::INJECTABLE)]);
        let injected =
            RequiredFields::injected_fields(Path::new(&relative), source, Self::CLASS, &injectable);
        owner_table(
            Self::language(extension),
            source,
            &relative,
            &injected,
            Self::NO_EXTRA,
            true,
        )
        .expect("owner table")
    }
}

fn assert_bare_and_explicit_members_build_the_same_owner_table(case: (&str, &str, &str)) {
    let (extension, source, receiver) = case;
    let explicit = source.replace(
        ImplicitMembers::BARE_UPDATE,
        &format!("{receiver}.{}", ImplicitMembers::BARE_UPDATE),
    );
    let bare_table = ImplicitMembers::table(extension, source);
    let explicit_table = ImplicitMembers::table(extension, &explicit);
    assert_eq!(bare_table, explicit_table, "{extension}");
    assert!(bare_table.contains(ImplicitMembers::COUNT), "{bare_table}");
    assert!(
        bare_table.contains(ImplicitMembers::INCREMENT),
        "{bare_table}"
    );
}

one_test_per_case!(
    implicit_members_keep_the_owner_table_of_explicit_members,
    assert_bare_and_explicit_members_build_the_same_owner_table,
    all ImplicitMembers::ALL,
    [
        csharp => ImplicitMembers::ALL[0],
        kotlin => ImplicitMembers::ALL[1],
        swift => ImplicitMembers::ALL[2],
    ]
);
