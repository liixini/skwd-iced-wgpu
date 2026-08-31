use super::required_features;

#[test]
fn bc_feature_policy() {
    let expected = if cfg!(feature = "texture-compression-bc") {
        wgpu::Features::TEXTURE_COMPRESSION_BC
    } else {
        wgpu::Features::empty()
    };
    assert_eq!(required_features(true), expected);
    assert_eq!(required_features(false), wgpu::Features::empty());
}
