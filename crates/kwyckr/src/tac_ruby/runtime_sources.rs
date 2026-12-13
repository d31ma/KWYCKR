use crate::web_runtime::{RuntimeSources, WebRuntimeStep};

pub(crate) struct RubyRuntimeSources;

impl RubyRuntimeSources {
    pub(crate) const GLUE: &'static str =
        include_str!("../../../../runtimes/ruby-web/ruby-runtime.js");
    pub(crate) const NOTICES: &'static str =
        include_str!("../../../../runtimes/ruby-web/THIRD_PARTY_NOTICES.txt");
    pub(crate) const BUILD_CONFIG: &'static str = "build-config.rb";
    pub(crate) const SOURCES: RuntimeSources = RuntimeSources::new(
        WebRuntimeStep::new("Ruby"),
        Self::PINNED_SOURCES,
        &Self::FILES,
    );
    const PINNED_SOURCES: &'static str = include_str!("../../../../runtimes/ruby-web/sources.txt");
    const FILES: [(&'static str, &'static str); 9] = [
        ("sources.txt", Self::PINNED_SOURCES),
        (
            Self::BUILD_CONFIG,
            include_str!("../../../../runtimes/ruby-web/build-config.rb"),
        ),
        (
            "build-config.rb.lock",
            include_str!("../../../../runtimes/ruby-web/build-config.rb.lock"),
        ),
        ("ruby-runtime.js", Self::GLUE),
        ("THIRD_PARTY_NOTICES.txt", Self::NOTICES),
        (
            "runtime-web/mrbgem.rake",
            include_str!("../../../../runtimes/ruby-web/runtime-web/mrbgem.rake"),
        ),
        (
            "runtime-web/mrblib/json.rb",
            include_str!("../../../../runtimes/ruby-web/runtime-web/mrblib/json.rb"),
        ),
        (
            "runtime-web/mrblib/prelude.rb",
            include_str!("../../../../runtimes/ruby-web/runtime-web/mrblib/prelude.rb"),
        ),
        (
            "runtime-web/src/runtime_web.c",
            include_str!("../../../../runtimes/ruby-web/runtime-web/src/runtime_web.c"),
        ),
    ];
}
