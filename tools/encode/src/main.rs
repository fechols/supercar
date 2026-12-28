use basisu_c_sys::{BasisTextureFormat, common, extra::*};
fn main() {
    basisu_encoder_init();
    for name in std::env::args().skip(1) {
        let raw = std::fs::read(format!("target/{name}.rgba")).unwrap();
        let width = ((raw.len() / 4) as f64).sqrt() as u32;
        let mut ctx = BasisuEncoder::new();
        ctx.set_image(SourceImage {
            data: &raw,
            format: SourceImageFormat::Rgba8,
            size: types::Extent3d {
                width,
                height: width,
                depth_or_array_layers: 1,
            },
        })
        .unwrap();
        let params = BasisuEncoderParams::new_with_linear_defaults(BasisTextureFormat::UastcLdr4x4)
            .with_flags(common::BU_COMP_FLAGS_GEN_MIPS_CLAMP);
        let bin = ctx.compress(params).unwrap();
        std::fs::write(format!("game/{name}.ktx2"), bin).unwrap();
    }
}
