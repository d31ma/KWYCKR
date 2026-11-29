pub mod companion {
    pub use crate::companion::owner_table;
}

pub mod migrate {
    pub use crate::migrate::{MigrationFix, VisibilityOff};
}

pub mod native {
    pub use crate::native::{JavaWebServices, RustCompanion, companion_prelude};
}

pub mod required_toolchain {
    pub use crate::required_toolchain::RequiredToolchain;
}

pub mod tac_dart {
    pub use crate::tac_dart::{build_all, prepare};
}

pub mod tac_doctor {
    pub mod known_toolchains {
        pub use crate::tac_doctor::known_toolchains::KnownToolchains;
    }
}

pub mod tac_lua {
    pub use crate::tac_lua::LuaRuntimeBuild;
}

pub mod tac_ruby {
    pub use crate::tac_ruby::RubyRuntimeBuild;
}

pub mod tac_web {
    pub use crate::tac_web::{BuildJobs, CppTools, WebLanguage, build_all};

    pub mod swift_tests {
        pub use crate::tac_web::swift_ready::swift_web_ready;
    }
}

pub mod template {
    pub mod required_fields {
        pub use crate::template::required_fields::RequiredFields;
    }
}

pub mod web_runtime {
    pub use crate::web_runtime::EmscriptenTool;
}
