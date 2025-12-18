//! Device management and lifecycle control
//!
//! This module provides the core device types and state management for
//! Coral Edge TPU accelerators using the typestate pattern.

use crate::error::{EdgeTpuError, Result};
use std::marker::PhantomData;

// Typestate markers (zero-sized types)
pub struct Uninitialized;
pub struct Open;
pub struct Closed;

// Placeholder device struct - will be implemented in Phase 2
pub struct EdgeTpuDevice<State> {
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
