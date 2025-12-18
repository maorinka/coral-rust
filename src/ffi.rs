//! FFI bridge to C++ shim layer using cxx
//!
//! This module contains the cxx::bridge declarations that define the
//! interface between Rust and the C++ driver shim.

#[cxx::bridge(namespace = "coral::shim")]
mod ffi {
    // Shared types visible to both Rust and C++

    struct ThermalStateData {
        temperature_celsius: f32,
        is_throttling: bool,
    }

    // C++ type declarations
    unsafe extern "C++" {
        include!("shim/shim.h");

        // Opaque C++ types
        type DriverShim;

        // Functions will be added in Phase 2
    }
}

// Re-export for internal use
pub use ffi::*;
