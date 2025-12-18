//! # Coral Edge TPU Driver for Rust
//!
//! Safe Rust FFI bridge to the Google Coral Edge TPU C++ driver (libedgetpu).
//!
//! This library provides a type-safe, idiomatic Rust interface for working with
//! USB Coral Edge TPU accelerators. It uses the typestate pattern to enforce
//! correct device lifecycle management at compile time.
//!
//! ## Features
//!
//! - **Type-safe FFI**: All C++ interactions through the `cxx` crate
//! - **Typestate pattern**: Compile-time enforcement of device states
//! - **Synchronous blocking API**: Matches hardware semantics
//! - **Zero-copy buffer passing**: Efficient inference execution
//! - **Test-first design**: Hardware integration tests included
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use coral_edge_tpu::device::enumerate;
//!
//! // Enumerate connected devices
//! let devices = enumerate()?;
//!
//! // Open first device
//! let mut device = devices.into_iter().next().unwrap().open()?;
//!
//! // Register model
//! let model = device.register_model(std::path::Path::new("model.tflite"))?;
//!
//! // Run inference
//! let input = vec![0u8; 224 * 224 * 3];
//! let output = device.execute_inference(model, &input)?;
//! # Ok::<(), coral_edge_tpu::error::EdgeTpuError>(())
//! ```

// Module declarations
pub mod device;
pub mod error;
pub mod ffi;
pub mod inference;
pub mod model;

// Re-export public types for convenient access
pub use device::{EdgeTpuDevice, PowerMode, ThermalState};
pub use error::{EdgeTpuError, Result};
pub use model::ModelHandle;

// Re-export enumerate function at crate root for convenience
pub use device::enumerate;
