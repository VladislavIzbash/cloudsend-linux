use std::env;
use std::path::Path;

use cbindgen::Config;

fn main() {
    println!("cargo::rerun-if-changed=src/ffi.rs");

    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    cbindgen::Builder::new()
        .with_config(Config { usize_is_size_t: true, ..Default::default() })
        .with_pragma_once(true)
        .with_namespace("cloudsend")
        .with_cpp_compat(true)
        .with_crate(&crate_dir)
        .generate()
        .expect("Unable to generate bindings")
        .write_to_file(Path::new(&crate_dir).join("include").join("cloudsend.h"));
}