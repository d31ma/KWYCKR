#[test]
fn the_page_lua_json_codec_matches_the_shared_one() {
    assert_eq!(
        include_str!("lua_json.lua"),
        dyckr_source::shared_runtimes::SharedRuntimes::LUA_JSON
    );
}
