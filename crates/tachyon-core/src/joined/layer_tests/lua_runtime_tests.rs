#![allow(clippy::expect_used)]

use crate::lua_source::LuaProgram;

use serde_json::json;

#[test]
fn a_yon_lua_socket_reports_a_deep_message_and_keeps_a_null_message() {
    let Some(program) = LuaProgram::new() else {
        return;
    };
    let runtime = program.file(
        "runtime.lua",
        &[
            dyckr_source::shared_runtimes::SharedRuntimes::LUA_JSON,
            include_str!("../../../../kyckr-handler/src/handler/preludes/yon.lua"),
        ],
    );
    let handler = program.file(
        "handler.lua",
        &[include_str!(
            "../../../../kwyckr/tests/fixtures/lua/socket_contract.lua"
        )],
    );
    let deep = format!("{}{}", "[".repeat(100), "]".repeat(100));
    let frames = [
        json!({ "request_id": "r1", "method": "GET" }),
        json!({ "request_id": "r1", "kind": "message", "body": { "data": deep } }),
        json!({ "request_id": "r1", "kind": "message", "body": { "data": "null" } }),
        json!({ "request_id": "r1", "kind": "message", "body": { "data": "[1,null,2]" } }),
    ]
    .iter()
    .flat_map(LuaProgram::frame)
    .collect::<Vec<u8>>();
    let output = program.run(&[runtime, handler], &[("YON_SOCKET_FRAMES", "1")], &frames);
    let text = LuaProgram::text(&output);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("messages=nil;[1,null,2]"), "{text}");
    assert!(
        text.contains(
            "errors=The socket message is not valid JSON, or it is nested more than 64 levels deep"
        ),
        "{text}"
    );
}
