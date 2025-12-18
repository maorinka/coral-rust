# Integration Tests

This directory contains hardware integration tests for the Coral Edge TPU driver.

## Requirements

- **Platform**: Linux x86_64 (Ubuntu 20.04+ recommended)
- **Hardware**: USB Coral Edge TPU accelerator
- **System Libraries**:
  - libusb-1.0-dev
  - libabsl-dev
  - libflatbuffers-dev

## Running Tests

### Run all tests (will skip if no hardware)
```bash
cargo test --test integration
```

### Run specific test
```bash
cargo test --test integration test_enumerate_no_panic
```

### Run hardware tests (requires device connected)
```bash
cargo test --test integration -- --ignored
```

### Run with output
```bash
cargo test --test integration -- --nocapture
```

## Test Organization

- `device_lifecycle.rs` - Device enumeration, open/close, lifecycle (US1)
- `model_loading.rs` - Model registration and loading (US2) *[Phase 4]*
- `inference.rs` - Inference execution tests (US3) *[Phase 4]*
- `power_management.rs` - Power modes and thermal state (US4) *[Phase 6]*

## Test-First Approach

Per Constitution Principle V, all tests are written BEFORE implementation:

1. Write test (it should FAIL)
2. Implement feature
3. Test should PASS
4. Refactor if needed

## Manual Verification Steps

Some tests require manual verification:

- **LED Blink**: Watch for Coral device LED to blink during `open()`
- **USB Disconnect**: Physically unplug device during operation tests
- **Multiple Devices**: Connect 2+ Coral devices for multi-device tests

## Troubleshooting

### "No devices found"
```bash
# Check USB connection
lsusb | grep "Global Unichip"

# Check permissions
sudo chmod 666 /dev/bus/usb/*/***  # Or add udev rules
```

### "Driver not available"
```bash
# Verify libedgetpu is linked
ldd target/debug/deps/libcoral_edge_tpu-*.so | grep edgetpu
```

### Tests hang
- Device may be in DFU mode - unplug/replug
- Another process may have device open
- Check dmesg for USB errors
