# Data Model: FFI Bridge and Driver Wrapper

**Feature**: 001-ffi-bridge-driver
**Date**: 2025-12-18

## Overview

This document defines the type system and state machines for the Rust FFI bridge to libedgetpu. The model uses typestate pattern for device lifecycle, opaque tokens for C++ resources, and explicit buffer ownership.

## Type Definitions

### Device Types (Typestate Pattern)

```rust
// State markers (zero-sized types)
pub struct Uninitialized;
pub struct Open;
pub struct Closed;

pub struct EdgeTpuDevice<State> {
    inner: Arc<Mutex<cxx::UniquePtr<ffi::DriverShim>>>,
    device_path: String,
    _state: PhantomData<State>,
}
```

**States**:
- `Uninitialized`: Device discovered but not opened
- `Open`: Device opened and ready for operations
- `Closed`: Device closed, resources released

**State Transitions**:
```
Uninitialized --[open()]-->  Open --[close()]-->  Closed
                               |
                               +--[Drop]-->  Closed (auto)
```

### Model Handle

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModelHandle {
    token: u64,
}
```

**Properties**:
- Opaque `u64` token from C++ shim
- Copy type (cheap to pass around)
- Valid only while device is Open
- Invalidated when device closes

### Inference Types

```rust
pub struct InferenceInput<'a> {
    data: &'a [u8],
    shape: Vec<usize>,
}

pub struct InferenceOutput {
    data: Vec<u8>,
    shape: Vec<usize>,
}
```

**Ownership**:
- Input: Rust owns buffer, passes immutable reference to C++
- Output: Rust pre-allocates buffer, C++ writes, Rust retains ownership

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum EdgeTpuError {
    #[error("Device not found")]
    DeviceNotFound,

    #[error("Device already open")]
    AlreadyOpen,

    #[error("USB communication error: {0}")]
    UsbError(String),

    #[error("Model loading failed: {0}")]
    ModelLoadError(String),

    #[error("Invalid model format: {0}")]
    InvalidModel(String),

    #[error("Inference failed: {0}")]
    InferenceError(String),

    #[error("Invalid buffer size: expected {expected}, got {actual}")]
    InvalidBufferSize { expected: usize, actual: usize },

    #[error("Device closed")]
    DeviceClosed,
}

pub type Result<T> = std::result::Result<T, EdgeTpuError>;
```

### Power Mode

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    Max,
    Standard,
}
```

### Thermal State

```rust
#[derive(Debug, Clone, Copy)]
pub struct ThermalState {
    pub temperature_celsius: f32,
    pub is_throttling: bool,
}
```

## State Machine: Device Lifecycle

### Uninitialized State

**Available Operations**:
- `enumerate() -> Vec<EdgeTpuDevice<Uninitialized>>` (static)
- `open(self) -> Result<EdgeTpuDevice<Open>>`

**Invariants**:
- Device path is valid
- No USB connection established
- No resources allocated

### Open State

**Available Operations**:
- `register_model(&mut self, path: &Path) -> Result<ModelHandle>`
- `execute_inference(&mut self, model: ModelHandle, input: &[u8]) -> Result<Vec<u8>>`
- `set_power_mode(&mut self, mode: PowerMode) -> Result<()>`
- `get_thermal_state(&self) -> Result<ThermalState>`
- `close(self) -> EdgeTpuDevice<Closed>`

**Invariants**:
- USB connection active
- Driver handle valid
- All registered models valid

**Drop Behavior**:
- Automatically calls `close()` on drop
- Invalidates all ModelHandles
- Releases USB resources

### Closed State

**Available Operations**: None (terminal state)

**Invariants**:
- USB connection released
- All ModelHandles invalidated
- No resources held

## Data Flow Diagrams

### Model Loading Flow

```
Rust                          C++ Shim                   libedgetpu
  |                              |                             |
  |--read .tflite file---------->|                             |
  |                              |                             |
  |--extract TPU executable----->|                             |
  |                              |                             |
  |--register_model(bytes)------>|                             |
  |                              |--RegisterExecutable()------>|
  |                              |                             |
  |                              |<--PackageReference----------|
  |                              |                             |
  |                              |--store in map[token]------->|
  |                              |                             |
  |<--Result<ModelHandle>--------|                             |
```

### Inference Flow

```
Rust                          C++ Shim                   libedgetpu
  |                              |                             |
  |--allocate output buffer----->|                             |
  |                              |                             |
  |--execute(token, input)------>|                             |
  |                              |--lookup model by token----->|
  |                              |                             |
  |                              |--Execute(input, output)---->|
  |                              |                             |
  |                              |<--USB transfer--------------|
  |                              |                             |
  |<--Result<()>-----------------|                             |
  |                              |                             |
  |--return output buffer------->|                             |
```

## Memory Ownership Rules

### Rule 1: Rust Owns Buffers
- Model data: Rust `Vec<u8>`, passed as `&[u8]` to C++
- Input data: Rust `&[u8]`, C++ reads synchronously
- Output data: Rust `Vec<u8>`, C++ writes synchronously

### Rule 2: C++ Owns Driver Objects
- `darwinn::driver::Driver` owned by C++ via `std::unique_ptr`
- `PackageReference` stored in C++ `std::map`
- Rust holds `cxx::UniquePtr<DriverShim>` (ownership transferred)

### Rule 3: No Cross-Language Heap Allocations
- C++ never allocates for Rust
- Rust never allocates for C++
- Slices used for zero-copy passing

## Concurrency Model

### Thread Safety

```rust
// Arc allows sharing across threads
// Mutex serializes USB access
type SharedDriver = Arc<Mutex<cxx::UniquePtr<ffi::DriverShim>>>;
```

**Guarantees**:
- Multiple threads can hold `Arc` to device
- Only one thread executes USB operation at a time
- Mutex guards against concurrent access

**Usage Pattern**:
```rust
let device = EdgeTpuDevice::open(...)?;
let device_clone = device.clone(); // Arc clone

// Thread 1
thread::spawn(move || {
    device.execute_inference(model, input)?;
});

// Thread 2
thread::spawn(move || {
    device_clone.get_thermal_state()?;
});
```

## Validation Rules

### Model Registration
- File must exist and be readable
- Must be valid FlatBuffers format
- Must contain `edgetpu-custom-op` custom operator
- Custom op must have `custom_options` field

### Inference Execution
- Model must be registered (valid token)
- Input buffer size must match model input tensor size
- Output buffer pre-allocated to match model output tensor size
- Device must be in Open state

### Power Mode
- Only `Max` or `Standard` allowed
- Cannot set on Closed device

## Summary

| Type | Purpose | Ownership | Thread-Safe |
|------|---------|-----------|-------------|
| `EdgeTpuDevice<State>` | Stateful device handle | Rust (Arc) | Yes (Mutex) |
| `ModelHandle` | Opaque model token | Rust (Copy) | Yes (immutable) |
| `InferenceInput` | Input buffer wrapper | Rust | Yes (immutable ref) |
| `InferenceOutput` | Output buffer | Rust | Yes (owned) |
| `EdgeTpuError` | Error enum | Rust | Yes (Copy) |

