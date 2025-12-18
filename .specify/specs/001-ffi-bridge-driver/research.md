# Technical Research: FFI Bridge and Driver Wrapper

**Feature**: 001-ffi-bridge-driver
**Date**: 2025-12-18

## Research Overview

This document consolidates technical research for implementing a Rust FFI bridge to the Google Coral Edge TPU C++ driver.

## R1: libedgetpu Integration Strategy

### Decision
Vendor libedgetpu as Git submodule and compile minimal DarwiNN driver source files for USB.

### Rationale
- No pre-built binaries available; source compilation required
- Selective compilation reduces dependencies
- Vendoring ensures reproducible builds

### Implementation
Add as submodule:
```bash
git submodule add https://github.com/google-coral/libedgetpu vendor/libedgetpu
```

Required source files: driver/usb/*.cc, driver/driver_factory.cc, port/default/*.cc

### Alternatives Considered
- Dynamic linking: Rejected (no stable ABI)
- Bazel build: Rejected (Cargo incompatibility)

## R2: cxx Bridge Design

### Decision
Use cxx::bridge macro with UniquePtr wrappers for C++ types.

### Rationale
- Compile-time type safety
- Zero-cost abstraction
- Automatic RAII cleanup

### Pattern
Rust declares extern C++ functions, C++ implements with rust::Result<T>.

### Alternatives Considered
- bindgen: Rejected (unsafe, no type safety)
- cbindgen: Rejected (C-only, no C++ features)

## R3: TFLite Parsing

### Decision
Use flatbuffers crate to parse .tflite and extract Edge TPU executable from custom op.

### Rationale
- Standard FlatBuffers format
- Minimal dependencies vs TensorFlow runtime

### Implementation
Parse model, find edgetpu-custom-op, extract custom_options bytes.

### Alternatives Considered
- TF Lite C API: Rejected (heavy dependencies)
- Manual parsing: Rejected (fragile)

## R4: Typestate Pattern

### Decision
Use zero-sized type markers (Uninitialized, Open, Closed) with PhantomData.

### Rationale
- Compile-time state enforcement
- Zero runtime cost
- Clear API transitions

### Pattern
State transitions consume self, return new state. Drop impl auto-closes.

### Alternatives Considered
- Runtime checks: Rejected (panics vs compile errors)

## R5: Concurrency

### Decision
Use Mutex (not RwLock) for driver access.

### Rationale
- USB is serial
- Simpler than RwLock
- Aligns with synchronous API principle

### Alternatives Considered
- RwLock: Rejected (no benefit for serial ops)
- No sync: Rejected (unsafe)

## Summary

| Area | Decision | Rationale |
|------|----------|-----------|
| libedgetpu | Vendor submodule | No binaries, reproducibility |
| FFI | cxx + UniquePtr | Type safety, RAII |
| TFLite | flatbuffers crate | Standard format |
| Typestate | ZST markers | Compile-time checks |
| Concurrency | Mutex | Serial USB |

All unknowns resolved. Ready for Phase 1.
