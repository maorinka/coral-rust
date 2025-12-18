# Rust API Contract

**Feature**: 001-ffi-bridge-driver
**Date**: 2025-12-18

## Overview

This contract defines the public Rust API surface for the Edge TPU FFI bridge. All functions are synchronous and blocking.

## Module: `edge_tpu`

### Device Discovery and Initialization

#### `fn enumerate() -> Result<Vec<EdgeTpuDevice<Uninitialized>>>`

**Purpose**: Discover all connected USB Coral Edge TPU devices.

**Returns**:
- `Ok(Vec<...>)`: List of uninitialized devices (may be empty)
- `Err(EdgeTpuError)`: If USB enumeration fails

**Example**:
```rust
let devices = edge_tpu::enumerate()?;
println!("Found {} devices", devices.len());
```

---

#### `EdgeTpuDevice<Uninitialized>::open(self) -> Result<EdgeTpuDevice<Open>>`

**Purpose**: Open USB connection to device and initialize driver.

**Parameters**:
- `self`: Consumes uninitialized device

**Returns**:
- `Ok(EdgeTpuDevice<Open>)`: Device ready for operations
- `Err(EdgeTpuError::UsbError)`: If USB connection fails
- `Err(EdgeTpuError::AlreadyOpen)`: If device already opened

**Side Effects**:
- Device LED blinks during initialization
- USB resources allocated

**Example**:
```rust
let device = devices.into_iter().next().unwrap();
let mut open_device = device.open()?;
```

---

### Model Management

#### `EdgeTpuDevice<Open>::register_model(&mut self, path: &Path) -> Result<ModelHandle>`

**Purpose**: Load `.tflite` model and register with driver.

**Parameters**:
- `path`: Path to compiled Edge TPU `.tflite` file

**Returns**:
- `Ok(ModelHandle)`: Token for subsequent inference calls
- `Err(EdgeTpuError::ModelLoadError)`: If file cannot be read
- `Err(EdgeTpuError::InvalidModel)`: If `.tflite` invalid or missing Edge TPU custom op

**Preconditions**:
- Device must be in Open state
- File must exist and be readable
- Model must be compiled for Edge TPU

**Example**:
```rust
let model = open_device.register_model(Path::new("model.tflite"))?;
```

---

### Inference Execution

#### `EdgeTpuDevice<Open>::execute_inference(&mut self, model: ModelHandle, input: &[u8]) -> Result<Vec<u8>>`

**Purpose**: Run inference on the Edge TPU.

**Parameters**:
- `model`: Token from `register_model()`
- `input`: Input tensor data (raw bytes)

**Returns**:
- `Ok(Vec<u8>)`: Output tensor data
- `Err(EdgeTpuError::InferenceError)`: If hardware execution fails
- `Err(EdgeTpuError::InvalidBufferSize)`: If input size mismatches model

**Behavior**:
- Blocks until inference completes (typically <10ms)
- Validates input size against model expectations
- Pre-allocates output buffer based on model metadata

**Example**:
```rust
let input = vec![0u8; 224 * 224 * 3]; // RGB image
let output = open_device.execute_inference(model, &input)?;
```

---

### Power Management

#### `EdgeTpuDevice<Open>::set_power_mode(&mut self, mode: PowerMode) -> Result<()>`

**Purpose**: Set device power/clock mode.

**Parameters**:
- `mode`: `PowerMode::Max` or `PowerMode::Standard`

**Returns**:
- `Ok(())`: Mode set successfully
- `Err(EdgeTpuError::UsbError)`: If communication fails

**Effects**:
- `Max`: Higher performance, more power consumption
- `Standard`: Balanced performance and power

**Example**:
```rust
open_device.set_power_mode(PowerMode::Max)?;
```

---

#### `EdgeTpuDevice<Open>::get_thermal_state(&self) -> Result<ThermalState>`

**Purpose**: Query current device temperature and throttling status.

**Returns**:
- `Ok(ThermalState)`: Temperature in Celsius and throttle flag
- `Err(EdgeTpuError::UsbError)`: If query fails

**Example**:
```rust
let thermal = open_device.get_thermal_state()?;
if thermal.is_throttling {
    println!("Device throttling at {}°C", thermal.temperature_celsius);
}
```

---

### Device Lifecycle

#### `EdgeTpuDevice<Open>::close(self) -> EdgeTpuDevice<Closed>`

**Purpose**: Explicitly close device and release resources.

**Parameters**:
- `self`: Consumes open device

**Returns**:
- `EdgeTpuDevice<Closed>`: Terminal state

**Side Effects**:
- All `ModelHandle` tokens invalidated
- USB resources released
- Device can be reopened by enumerating again

**Example**:
```rust
let closed_device = open_device.close();
```

**Note**: If `close()` not called, `Drop` impl automatically closes on scope exit.

---

## Type Definitions

### `EdgeTpuDevice<State>`

Generic device handle parameterized by state.

**States**:
- `Uninitialized`: Discovered but not opened
- `Open`: Ready for operations
- `Closed`: Terminated

### `ModelHandle`

```rust
pub struct ModelHandle {
    token: u64, // Opaque
}
```

**Properties**:
- `Copy`, `Clone`, `PartialEq`, `Eq`, `Hash`
- Valid only while device is Open
- Invalidated on device close

### `PowerMode`

```rust
pub enum PowerMode {
    Max,      // Maximum performance
    Standard, // Balanced
}
```

### `ThermalState`

```rust
pub struct ThermalState {
    pub temperature_celsius: f32,
    pub is_throttling: bool,
}
```

### `EdgeTpuError`

```rust
pub enum EdgeTpuError {
    DeviceNotFound,
    AlreadyOpen,
    UsbError(String),
    ModelLoadError(String),
    InvalidModel(String),
    InferenceError(String),
    InvalidBufferSize { expected: usize, actual: usize },
    DeviceClosed,
}
```

---

## Thread Safety

All operations are thread-safe via internal `Arc<Mutex<...>>`:
- Multiple threads can hold references to the same device
- Operations serialize through `Mutex`
- Safe to share across threads with `.clone()`

**Example**:
```rust
let device1 = open_device.clone();
let device2 = open_device.clone();

let handle1 = thread::spawn(move || {
    device1.execute_inference(model, input1)
});

let handle2 = thread::spawn(move || {
    device2.execute_inference(model, input2)
});
```

---

## Error Handling

All fallible operations return `Result<T, EdgeTpuError>`. Errors contain descriptive messages extracted from C++ `absl::Status`.

**Best Practices**:
- Always handle errors; do not `unwrap()` in production
- Use `?` operator for propagation
- Match on specific error types for recovery logic

