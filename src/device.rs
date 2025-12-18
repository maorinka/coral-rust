//! Device management and lifecycle control
//!
//! This module provides the core device types and state management for
//! Coral Edge TPU accelerators using the typestate pattern.

use crate::error::{EdgeTpuError, Result};
use crate::ffi::DriverShim;
use cxx::UniquePtr;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

// Typestate markers (zero-sized types)
pub struct Uninitialized;
pub struct Open;
pub struct Closed;

/// Core device handle with typestate pattern
///
/// The device progresses through states: Uninitialized → Open → Closed
/// Each state transition is enforced at compile time.
pub struct EdgeTpuDevice<State> {
    pub(crate) inner: Arc<Mutex<UniquePtr<DriverShim>>>,
    pub(crate) device_path: String,
    _state: PhantomData<State>,
}

// Power mode enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    Max,
    Standard,
}

// Thermal state struct
#[derive(Debug, Clone, Copy)]
pub struct ThermalState {
    pub temperature_celsius: f32,
    pub is_throttling: bool,
}

// Enumerate function - placeholder
pub fn enumerate() -> Result<Vec<EdgeTpuDevice<Uninitialized>>> {
    // Will be implemented in Phase 3
    Ok(vec![])
}
