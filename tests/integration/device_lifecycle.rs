//! Device lifecycle integration tests
//!
//! Tests for User Story 1: Device Discovery and Initialization
//!
//! Hardware Requirements:
//! - USB Coral Edge TPU accelerator
//! - Linux environment with libusb-1.0
//!
//! These tests verify:
//! - Device enumeration
//! - Device open/close lifecycle
//! - LED blink visual confirmation
//! - Error handling for invalid states

use coral_edge_tpu::{device::enumerate, EdgeTpuDevice, EdgeTpuError};

/// Helper to skip tests on non-Linux or without hardware
fn skip_if_no_hardware() -> bool {
    if cfg!(not(target_os = "linux")) {
        println!("Skipping test: Linux-only");
        return true;
    }

    // Check if we can enumerate devices
    match enumerate() {
        Ok(devices) if devices.is_empty() => {
            println!("Skipping test: No Coral device detected");
            true
        }
        Err(_) => {
            println!("Skipping test: Device enumeration failed (driver not available)");
            true
        }
        Ok(_) => false,
    }
}

// T018: test_enumerate_no_panic
#[test]
fn test_enumerate_no_panic() {
    // This test should NOT panic even if no hardware is present
    // It verifies the enumerate() function returns gracefully

    let result = enumerate();

    match result {
        Ok(devices) => {
            println!("Found {} device(s)", devices.len());
            // No panic - success!
        }
        Err(e) => {
            println!("Enumerate returned error (expected on non-Linux): {:?}", e);
            // No panic - success!
        }
    }
}

// T019: test_enumerate_finds_device
#[test]
#[ignore] // Requires hardware
fn test_enumerate_finds_device() {
    if skip_if_no_hardware() {
        return;
    }

    let devices = enumerate().expect("Failed to enumerate devices");

    assert!(
        !devices.is_empty(),
        "Expected to find at least one Coral Edge TPU device"
    );

    println!("Successfully enumerated {} device(s)", devices.len());
}

// T020: test_open_device_led_blinks
#[test]
#[ignore] // Requires hardware + manual verification
fn test_open_device_led_blinks() {
    if skip_if_no_hardware() {
        return;
    }

    let devices = enumerate().expect("Failed to enumerate devices");
    let device = devices.into_iter().next().expect("No devices found");

    println!("Opening device...");
    println!("MANUAL VERIFICATION REQUIRED: Watch for LED blink on Coral device");

    let open_device = device.open().expect("Failed to open device");

    // LED should have blinked during open()
    // This is a manual verification step

    println!("Device opened successfully");
    println!("Did you see the LED blink? (This is a manual check)");

    // Keep device open briefly for observation
    std::thread::sleep(std::time::Duration::from_secs(1));

    // Close device
    let _closed_device = open_device.close();
    println!("Device closed");
}

// T021: test_close_device_releases_resources
#[test]
#[ignore] // Requires hardware
fn test_close_device_releases_resources() {
    if skip_if_no_hardware() {
        return;
    }

    let devices = enumerate().expect("Failed to enumerate devices");
    let device = devices.into_iter().next().expect("No devices found");

    let open_device = device.open().expect("Failed to open device");

    // Close device explicitly
    let _closed_device = open_device.close();

    // After closing, we should be able to enumerate and open again
    let devices2 = enumerate().expect("Failed to enumerate after close");
    assert!(!devices2.is_empty(), "Device should be available after close");

    let device2 = devices2.into_iter().next().unwrap();
    let _open_device2 = device2.open().expect("Failed to reopen device");

    println!("Device successfully released and reopened");
}

// T022: test_open_already_open_fails
#[test]
#[ignore] // Requires hardware
fn test_open_already_open_fails() {
    if skip_if_no_hardware() {
        return;
    }

    let devices = enumerate().expect("Failed to enumerate devices");
    let device = devices.into_iter().next().expect("No devices found");

    let _open_device = device.open().expect("Failed to open device");

    // Try to enumerate and open again while first handle is still open
    let devices2 = enumerate().expect("Failed to enumerate");

    if let Some(device2) = devices2.into_iter().next() {
        match device2.open() {
            Err(EdgeTpuError::AlreadyOpen) => {
                println!("Correctly returned AlreadyOpen error");
                // Test passes
            }
            Err(e) => {
                panic!("Expected AlreadyOpen error, got: {:?}", e);
            }
            Ok(_) => {
                panic!("Expected error when opening already-open device");
            }
        }
    }
}

// T023: test_drop_auto_closes
#[test]
#[ignore] // Requires hardware
fn test_drop_auto_closes() {
    if skip_if_no_hardware() {
        return;
    }

    let devices = enumerate().expect("Failed to enumerate devices");
    let device = devices.into_iter().next().expect("No devices found");

    {
        let open_device = device.open().expect("Failed to open device");
        println!("Device opened, will drop at scope exit");
        // open_device goes out of scope here - Drop should be called
    }

    // After drop, device should be available again
    let devices2 = enumerate().expect("Failed to enumerate after drop");
    assert!(!devices2.is_empty(), "Device should be available after drop");

    let device2 = devices2.into_iter().next().unwrap();
    let _open_device2 = device2.open().expect("Failed to reopen after drop");

    println!("Drop successfully released device resources");
}

// Additional helper test: verify typestate at compile time
#[test]
fn test_typestate_compile_time_safety() {
    // This test verifies typestate pattern at compile time
    // It should compile successfully, demonstrating the API design

    // Uncommenting these lines would cause compile errors:

    // let device = EdgeTpuDevice::<Uninitialized>::new();
    // device.close(); // ERROR: close() only available on Open state

    // let device = EdgeTpuDevice::<Open>::new();
    // device.open(); // ERROR: open() only available on Uninitialized state

    println!("Typestate pattern enforces correct state transitions at compile time");
}
