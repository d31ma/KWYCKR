use crate::web_runtime::{RuntimeSources, WebRuntimeStep};

pub(crate) struct LuaRuntimeSources;

impl LuaRuntimeSources {
    pub(crate) const GLUE: &'static str =
        include_str!("../../../../runtimes/lua-web/lua-runtime.js");
    pub(crate) const NOTICES: &'static str =
        include_str!("../../../../runtimes/lua-web/THIRD_PARTY_NOTICES.txt");
    pub(crate) const RUNTIME_SOURCE: &'static str = "lua_runtime.c";
    pub(crate) const SOURCES: RuntimeSources = RuntimeSources::new(
        WebRuntimeStep::new("Lua"),
        include_str!("../../../../runtimes/lua-web/sources.txt"),
        &[
            (
                "sources.txt",
                include_str!("../../../../runtimes/lua-web/sources.txt"),
            ),
            (
                Self::RUNTIME_SOURCE,
                include_str!("../../../../runtimes/lua-web/lua_runtime.c"),
            ),
            ("lua-runtime.js", Self::GLUE),
            ("THIRD_PARTY_NOTICES.txt", Self::NOTICES),
        ],
    );
}
