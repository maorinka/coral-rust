# Quickstart Guide: Edge TPU FFI Bridge

**Feature**: 001-ffi-bridge-driver
**Date**: 2025-12-18

## Prerequisites

- Linux x86_64 (Ubuntu 20.04+)
- Rust 1.75+
- USB Coral Edge TPU device
- C++17 compiler (GCC 9+ or Clang 10+)

### System Dependencies

```bash
sudo apt install libusb-1.0-0-dev libabsl-dev libflatbuffers-dev
```

## Installation

### 1. Clone Repository

```bash
git clone https://github.com/your-org/coral-rust-rewrite
cd coral-rust-rewrite
```

### 2. Initialize Submodules

```bash
git submodule add https://github.com/google-coral/libedgetpu vendor/libedgetpu
git submodule update --init --recursive
```

### 3. Build

```bash
cargo build --release
```

## Basic Usage

### Device Discovery

```rust
use edge_tpu::{enumerate, PowerMode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Find connected devices
    let devices = enumerate()?;
    println!("Found {} Edge TPU devices", devices.len());

    if devices.is_empty() {
        eprintln!("No devices found. Is USB Coral plugged in?");
        return Ok(());
    }

    // Open first device
    let device = devices.into_iter().next().unwrap();
    let mut open_device = device.open()?;
    println!("Device opened. LED should blink.");

    Ok(())
}
```

### Load Model and Run Inference

```rust
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let devices = enumerate()?;
    let mut device = devices[0].open()?;

    // Load compiled Edge TPU model
    let model = device.register_model(Path::new("models/mobilenet_ssd.tflite"))?;
    println!("Model registered");

    // Prepare input (224x224 RGB image)
    let input = vec![0u8; 224 * 224 * 3];

    // Run inference
    let output = device.execute_inference(model, &input)?;
    println!("Inference complete. Output size: {} bytes", output.len());

    Ok(())
}
```

### Power Management

```rust
// Set to max performance
device.set_power_mode(PowerMode::Max)?;

// Run inference
let output = device.execute_inference(model, &input)?;

// Check thermal state
let thermal = device.get_thermal_state()?;
if thermal.is_throttling {
    println!("Warning: Device throttling at {}°C", thermal.temperature_celsius);
    device.set_power_mode(PowerMode::Standard)?;
}
```

### Multi-threaded Inference

```rust
use std::thread;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let devices = enumerate()?;
    let device = devices[0].open()?;

    // Clone for thread safety (Arc<Mutex> internally)
    let device1 = device.clone();
    let device2 = device.clone();

    let handle1 = thread::spawn(move || {
        let output = device1.execute_inference(model, &input1)?;
        Ok::<_, edge_tpu::EdgeTpuError>(output)
    });

    let handle2 = thread::spawn(move || {
        let output = device2.execute_inference(model, &input2)?;
        Ok::<_, edge_tpu::EdgeTpuError>(output)
    });

    let result1 = handle1.join().unwrap()?;
    let result2 = handle2.join().unwrap()?;

    Ok(())
}
```

## Testing

### Hardware Tests

Requires physical USB Coral device.

```bash
# Run integration tests
cargo test --test integration -- --test-threads=1

# Verify LED blink
cargo test device_lifecycle -- --nocapture
```

### Manual Verification

```bash
# Check device detected by kernel
lsusb | grep "Global Unichip"

# Should show Coral device in runtime mode (not DFU)

# Check kernel logs
dmesg | tail -20
```

## Troubleshooting

### Device Not Found

```bash
# Check USB permissions
sudo usermod -a -G plugdev $USER
# Log out and back in

# Create udev rule
echo 'SUBSYSTEM=="usb", ATTRS{idVendor}=="1a6e", ATTRS{idProduct}=="089a", MODE="0666"' | \
  sudo tee /etc/udev/rules.d/99-edgetpu.rules
sudo udevadm control --reload-rules
```

### Compilation Errors

```bash
# Verify C++ compiler
g++ --version  # Should be 9.0+

# Check system libraries
pkg-config --libs libusb-1.0 absl_status flatbuffers
```

### Model Loading Fails

```bash
# Verify model is Edge TPU compiled
# Should contain "edgetpu-custom-op" operator

# Re-compile model with Edge TPU compiler
edgetpu_compiler model.tflite
```

## Next Steps

- Read API documentation in contracts/rust_api.md
- Review constitution for FFI safety principles
- Run full test suite with `cargo test`
- Explore examples in tests/integration/

## Performance Tips

- Use PowerMode::Max for latency-critical workloads
- Monitor thermal state to prevent throttling
- Pre-allocate buffers to avoid allocation overhead
- Keep models loaded (registration is expensive)

