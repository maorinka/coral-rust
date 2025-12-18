# Implementation Plan: FFI Bridge and Driver Wrapper

**Branch**: `001-ffi-bridge-driver` | **Date**: 2025-12-18 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `.specify/specs/001-ffi-bridge-driver/spec.md`

## Summary

Build a safe Rust FFI bridge to the Google Coral Edge TPU C++ driver (libedgetpu), enabling USB device enumeration, model loading, and inference execution. Uses `cxx` crate for type-safe FFI, typestate pattern for device lifecycle management, token-based handles for C++ resources, and `flatbuffers` crate for `.tflite` parsing. The implementation wraps the internal `darwinn::driver` classes and exposes a synchronous blocking API to Rust.

## Technical Context

**Language/Version**: Rust 1.75+ (2021 edition), C++17
**Primary Dependencies**:
- Rust: `cxx` 1.0 (FFI bridge), `flatbuffers` 24.0 (model parsing), `thiserror` 1.0 (error types)
- C++: libedgetpu (vendored), libusb-1.0, libabsl, libflatbuffers
- Build: `cc` 1.0, `cxx-build` 1.0 (compile C++ shim)

**Storage**: File system (`.tflite` model files)
**Testing**: `cargo test` (integration tests with real hardware), manual verification (LED blink, `lsusb`)
**Target Platform**: Linux x86_64 (Ubuntu 20.04+, kernel 5.4+)
**Project Type**: Single Rust library crate with C++ FFI shim
**Performance Goals**:
- Model loading: <500ms for typical MobileNet SSD
- Single inference: <10ms for 224x224 image input
- Zero-copy buffer passing across FFI boundary

**Constraints**:
- USB communication is serial (synchronized via `Mutex`)
- Blocking I/O only (no async/await in core API)
- Linux-only for Phase 1 (Windows/macOS deferred)
- Real hardware required for integration tests

**Scale/Scope**:
- Single USB device support initially (multi-device later)
- ~2000 LOC Rust + ~500 LOC C++ shim
- 4 user stories (device init, model loading, inference, power mgmt)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

### Principle I: FFI Safety First ✅ PASS
- **Compliance**: Using `cxx` crate exclusively for all FFI boundaries
- **Evidence**: All C++ types wrapped in `cxx::UniquePtr` or POD types, no raw pointers exposed to Rust

### Principle II: Token-Based Resource Handles ✅ PASS
- **Compliance**: C++ shim maintains `std::map<uint64_t, PackageReference>` for registered models
- **Evidence**: Atomic counter generates tokens, Rust receives opaque `u64` handles

### Principle III: Synchronous Blocking API ✅ PASS
- **Compliance**: All public Rust APIs are synchronous blocking functions
- **Evidence**: `Arc<Mutex<UniquePtr<DriverShim>>>` serializes USB access, no async/await

### Principle IV: USB Device Lifecycle Management ✅ PASS
- **Compliance**: Typestate pattern enforces state transitions at compile time
- **Evidence**: `UninitializedDevice` → `OpenDevice` → `ClosedDevice`, `Drop` impl calls `Close()`

### Principle V: Test-First Hardware Integration ✅ PASS
- **Compliance**: Integration tests written before shim implementation
- **Evidence**: Test plan defined in spec.md, includes LED verification and `lsusb` checks

### Principle VI: Memory Ownership Clarity ✅ PASS
- **Compliance**: Explicit buffer ownership rules documented
- **Evidence**: Rust owns all buffers, C++ reads/writes synchronously, no cross-language heap allocations

### Principle VII: Error Propagation ✅ PASS
- **Compliance**: All C++ errors converted to `Result<T, String>` at FFI boundary
- **Evidence**: Shim extracts `absl::Status::ToString()`, Rust never panics on driver errors

**GATE RESULT**: ✅ All principles satisfied. Proceed to Phase 0.

## Project Structure

### Documentation (this feature)

```text
.specify/specs/001-ffi-bridge-driver/
├── spec.md              # Feature specification (✅ complete)
├── plan.md              # This file (in progress)
├── research.md          # Phase 0: Technical research
├── data-model.md        # Phase 1: Type definitions and state machines
├── quickstart.md        # Phase 1: Developer quickstart guide
├── contracts/           # Phase 1: API contracts
│   ├── rust_api.md      # Public Rust API surface
│   └── shim_api.md      # C++ shim FFI contract
└── tasks.md             # Phase 2: Implementation tasks (not created by /speckit.plan)
```

### Source Code (repository root)

```text
coral-rust-rewrite/
├── src/
│   ├── lib.rs           # Public API: EdgeTpu trait, type exports
│   ├── device.rs        # Typestate device types (UninitializedDevice, OpenDevice)
│   ├── model.rs         # Model loading (.tflite parsing, executable extraction)
│   ├── inference.rs     # Inference request/result types
│   ├── error.rs         # Error types (EdgeTpuError enum)
│   └── ffi.rs           # cxx bridge module (generated code)
│
├── shim/
│   ├── shim.h           # C++ shim header (cxx bridge declarations)
│   ├── shim.cc          # C++ shim implementation (driver wrapper)
│   └── driver_wrapper.h # Internal wrapper for darwinn::driver::Driver
│
├── tests/
│   ├── integration/
│   │   ├── device_lifecycle.rs     # Test: enumerate, open, close
│   │   ├── model_loading.rs        # Test: load .tflite, extract executable
│   │   ├── inference.rs            # Test: run single inference
│   │   └── power_management.rs    # Test: power modes, thermal state
│   └── fixtures/
│       └── mobilenet_ssd.tflite   # Test model artifact
│
├── build.rs             # Build script: compile C++ shim, link libedgetpu
├── Cargo.toml           # Rust dependencies and metadata
├── .gitmodules          # Git submodule for libedgetpu (vendored)
└── vendor/
    └── libedgetpu/      # Git submodule: google-coral/libedgetpu
```

**Structure Decision**: Single Rust library crate with embedded C++ shim layer. The shim is compiled as part of `build.rs` and statically linked into the Rust binary. This approach keeps all FFI logic in one place and avoids dynamic library complexity.

## Complexity Tracking

> No constitution violations. Table intentionally left empty.
