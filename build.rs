/// The purpose of using build script is that I don't want to parse CARGO_PKG_VERSION at runtime.

use std::array;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let write_path = Path::new(&out_dir).join("constants.rs");
    let code = format!("pub const PKG_VERSION_U32: u32 = {};", pkg_version_u32());
    fs::write(write_path, code).unwrap();
}

fn pkg_version_u32() -> u32 {
    let pkg_version = env!("CARGO_PKG_VERSION");
    let mut split = pkg_version.split('.');
    let [major, minor, patch]: [u32; 3] = array::from_fn(|_| {
        split.next().unwrap().parse().unwrap()
    });
    if major >= (1 << 8) || minor >= (1 << 16) || patch >= (1 << 8) {
        panic!("Supported pkg_version range is 0~255 for major and patch, and 0~65535 for minor");
    }
    (major << 24) + (minor << 8) + patch
}