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
        include!("shim/driver_wrapper.h");

        // Opaque C++ types
        type DriverShim;

        // Constructor - creates new DriverShim instance
        fn new_driver_shim() -> UniquePtr<DriverShim>;

        // Device lifecycle functions (Phase 3 implementation)
        // fn enumerate_devices() -> Result<Vec<String>>;
        // fn open_device(shim: Pin<&mut DriverShim>, device_path: &str) -> Result<()>;
        // fn close_device(shim: Pin<&mut DriverShim>);

        // Model registration functions (Phase 4 implementation)
        // fn register_model(shim: Pin<&mut DriverShim>, model_data: &[u8]) -> Result<u64>;

        // Inference execution functions (Phase 5 implementation)
        // fn execute_inference(shim: Pin<&mut DriverShim>, model_token: u64,
        //                     input: &[u8], output: &mut [u8]) -> Result<()>;

        // Power management functions (Phase 6 implementation)
        // fn set_power_mode(shim: Pin<&mut DriverShim>, mode: i32) -> Result<()>;
        // fn get_thermal_state(shim: Pin<&mut DriverShim>) -> Result<ThermalStateData>;
    }
}

// Re-export for internal use
pub use ffi::*;
