// SPDX-License-Identifier: AGPL-3.0-only

use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=CORVUS_LLAMA_LIB_DIR");
    if env::var_os("CARGO_FEATURE_NATIVE").is_none() {
        return;
    }
    assert_eq!(
        env::var("CARGO_CFG_TARGET_OS").as_deref(),
        Ok("linux"),
        "native feature currently supports Linux only"
    );
    let directory = PathBuf::from(
        env::var_os("CORVUS_LLAMA_LIB_DIR").expect("set CORVUS_LLAMA_LIB_DIR to the CMake build"),
    );
    let library = directory.join("libcorvus_llama.so");
    assert!(library.is_file(), "native shared library not found");
    println!("cargo:rerun-if-changed={}", library.display());
    println!("cargo:rustc-link-search=native={}", directory.display());
    println!("cargo:rustc-link-lib=dylib=corvus_llama");
}
