# C++ Shim API Contract

**Feature**: 001-ffi-bridge-driver
**Date**: 2025-12-18

## Overview

This contract defines the C++ shim layer that bridges Rust and libedgetpu.

## Class: DriverShim

Key responsibilities:
- Wrap darwinn::driver::Driver
- Manage model token registry
- Convert absl::Status to rust::Result
- RAII cleanup

## Methods

### create_driver()
Factory function. Creates driver using DriverFactory::CreateDriver().

### open_device()
Opens USB connection. Device LED blinks.

### close_device()
Closes USB connection. Clears model registry.

### register_model(data)
Registers Edge TPU executable. Returns token.

### execute_inference(token, input, output)
Executes inference. Blocks until complete.

### set_power_mode(max_mode)
Sets PowerMode::kMax or PowerMode::kStandard.

### get_thermal_state()
Returns temperature and throttle status.

## Error Handling

All absl::Status converted to rust::Result via ToString().

## Memory Ownership

- Driver owned by unique_ptr
- Models in std::map
- Buffers: Rust owns, C++ reads/writes via rust::Slice

## Thread Safety

- Atomic token counter
- No internal mutexes (Rust Mutex guards)

## Build

Compiled via cxx_build. Links libedgetpu, libusb, libabsl.
