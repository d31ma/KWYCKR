#[test]
fn the_native_csharp_model_codec_matches_the_shared_one() {
    assert_eq!(
        include_str!("models/TacModels.cs"),
        crate::behavior::CsharpTaskModels::codec()
    );
}
