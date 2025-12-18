// Build script for coral-edge-tpu FFI bridge
// Compiles C++ shim layer and links against vendored libedgetpu

use std::env;
use std::path::PathBuf;

fn main() {
    // Tell Cargo to rerun if build files change
    println!("cargo:rerun-if-changed=shim/shim.h");
    println!("cargo:rerun-if-changed=shim/shim.cc");
    println!("cargo:rerun-if-changed=shim/driver_wrapper.h");
    println!("cargo:rerun-if-changed=src/ffi.rs");

    // Configure cxx bridge
    cxx_build::bridge("src/ffi.rs")
        .file("shim/shim.cc")
        .flag_if_supported("-std=c++17")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wextra")
        .include("shim")
        .include("vendor/libedgetpu")
        .include("vendor/libedgetpu/tflite/public")
        .compile("coral_shim");

    // Link against system libraries (Phase 1: Linux only)
    println!("cargo:rustc-link-lib=usb-1.0");
    println!("cargo:rustc-link-lib=absl_status");
    println!("cargo:rustc-link-lib=absl_strings");

    // Note: Full libedgetpu compilation will be added in implementation
    // For now, we expect libedgetpu to be built separately
    // Phase 1 focuses on FFI bridge structure

    // Set library search paths
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search=native={}", out_dir.display());

    // Add vendor libedgetpu library path (when available)
    println!("cargo:rustc-link-search=native=vendor/libedgetpu/out");
}
