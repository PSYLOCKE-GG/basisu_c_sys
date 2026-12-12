//! The bindings in `src/bindings/` equal the output of bindgen for the C
//! headers. The build script writes that output to `OUT_DIR` when the
//! `bindgen` feature is on.
//!
//! To update the bindings after a header change, run:
//! `BASISU_C_SYS_UPDATE_BINDINGS=1 cargo test -p basisu_c_sys --features bindgen --test bindings`

use std::path::PathBuf;

const FILES: [&str; 3] = [
    "basisu_api_common.rs",
    "basisu_c_api.rs",
    "basisu_c_transcoder_api.rs",
];

#[test]
fn bindings_match_the_headers() {
    let update = std::env::var_os("BASISU_C_SYS_UPDATE_BINDINGS").is_some();
    let committed = PathBuf::from_iter([env!("CARGO_MANIFEST_DIR"), "src", "bindings"]);
    let mut stale = Vec::new();
    for file in FILES {
        let generated = std::fs::read_to_string(PathBuf::from_iter([env!("OUT_DIR"), file]))
            .expect("the build script writes the bindings with the bindgen feature")
            .replace("\r\n", "\n");
        let path = committed.join(file);
        if std::fs::read_to_string(&path).ok().as_deref() == Some(generated.as_str()) {
            continue;
        }
        if update {
            std::fs::write(&path, generated).expect("the bindings file must be written");
        } else {
            stale.push(file);
        }
    }
    assert!(
        stale.is_empty(),
        "src/bindings/ is stale for {stale:?}. Run this test with BASISU_C_SYS_UPDATE_BINDINGS=1 to update it."
    );
}
