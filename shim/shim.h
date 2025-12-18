// C++ shim header for Coral Edge TPU FFI bridge
// This file declares the C++ functions exposed to Rust via cxx::bridge

#pragma once

#include "rust/cxx.h"
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

namespace coral {
namespace shim {

// Forward declarations
class DriverShim;

// Device path type
using DevicePath = rust::String;

// Error result type
struct ErrorResult {
    bool success;
    rust::String error_message;
};

// Thermal state data
struct ThermalStateData {
    float temperature_celsius;
    bool is_throttling;
};

// FFI-safe functions exposed to Rust
// These will be declared in src/ffi.rs cxx::bridge

} // namespace shim
} // namespace coral
