//! A failed allocation in the codec gives an error and leaves the process and the encoder
//! usable.

use basisu_c_sys::{
    BasisTextureFormat,
    extra::{
        BasisuEncodeError, BasisuEncoder, BasisuEncoderParams, SourceImage, SourceImageFormat,
        basisu_encoder_init, fail_alloc_after, types,
    },
};

const SIDE: u32 = 64;

fn encoder(texels: &[u8]) -> BasisuEncoder {
    basisu_encoder_init();
    let mut encoder = BasisuEncoder::new();
    encoder
        .set_image(SourceImage {
            data: texels,
            format: SourceImageFormat::Rgba8,
            size: types::Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
        })
        .expect("set the image");
    encoder
}

fn params() -> BasisuEncoderParams {
    BasisuEncoderParams::new_with_linear_defaults(BasisTextureFormat::UastcLdr4x4)
}

fn texels() -> Vec<u8> {
    (0..SIDE * SIDE * 4).map(|index| (index * 7 % 251) as u8).collect()
}

#[test]
fn a_failed_allocation_in_the_compress_is_an_out_of_memory_error() {
    let texels = texels();
    let mut encoder = encoder(&texels);

    fail_alloc_after(1);
    let failed = encoder.compress(params());
    fail_alloc_after(0);

    assert_eq!(failed, Err(BasisuEncodeError::OutOfMemory));
    let encoded = encoder.compress(params()).expect("the next compress passes");
    assert_eq!(encoded, encoder.compress(params()).expect("compress again"));
}

#[test]
fn each_failed_allocation_of_a_compress_gives_an_error_and_no_abort() {
    let texels = texels();
    let mut encoder = encoder(&texels);
    let reference = encoder.compress(params()).expect("the reference compress");

    let mut failures = 0;
    for allocation in (1..=2048).step_by(7) {
        fail_alloc_after(allocation);
        let result = encoder.compress(params());
        fail_alloc_after(0);
        match result {
            Err(BasisuEncodeError::OutOfMemory) => failures += 1,
            Ok(bytes) => assert_eq!(bytes, reference),
            Err(other) => panic!("allocation {allocation}: {other}"),
        }
    }

    assert!(failures > 0);
    assert_eq!(encoder.compress(params()), Ok(reference));
}
