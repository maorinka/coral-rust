<!--
Sync Impact Report:
Version: 0.0.0 → 1.0.0 (Initial constitution)
Ratified: 2025-12-18
Principles Added:
  - I. FFI Safety First
  - II. Token-Based Resource Handles
  - III. Synchronous Blocking API
  - IV. USB Device Lifecycle Management
  - V. Test-First Hardware Integration
  - VI. Memory Ownership Clarity
  - VII. Error Propagation
Templates Status:
  - ✅ .specify/templates/plan-template.md (constitution gates align)
  - ✅ .specify/templates/spec-template.md (requirements structure compatible)
  - ✅ .specify/templates/tasks-template.md (task categorization supports principles)
-->

# Coral Rust Rewrite Constitution

## Core Principles

### I. FFI Safety First

Every interaction between Rust and C++ MUST use the `cxx` crate for type-safe FFI boundaries. Direct `unsafe` FFI bindings are prohibited except within the `cxx` bridge implementation itself.

**Non-Negotiable Rules:**
- All C++ types crossing the FFI boundary MUST be wrapped in `cxx::UniquePtr`, `cxx::SharedPtr`, or POD types
- No raw pointers may be passed across the FFI boundary
- String data MUST use `&str` (Rust→C++) or `String` (C++→Rust) via cxx conversion
- Lifetimes MUST be explicitly managed: Rust owns C++ objects via `UniquePtr`, never the reverse

**Rationale:** The C++ DarwiNN driver uses complex RAII objects (like `PackageReference`) that cannot safely cross into Rust without wrapper types. The `cxx` crate provides compile-time verification of FFI safety.

### II. Token-Based Resource Handles

All stateful C++ objects (models, inference contexts, device handles) MUST be represented in Rust as opaque numeric tokens, not pointers.

**Non-Negotiable Rules:**
- C++ shim layer maintains `std::map<uint64_t, T>` for each resource type
- Token generation uses atomic counters (never pointer addresses)
- Tokens are invalidated when the owning driver is closed
- Rust API returns `Result<Token>` on resource creation, consumes tokens on operations

**Rationale:** Prevents use-after-free, double-free, and dangling pointer bugs. Tokens can be safely copied, compared, and stored without lifetime concerns.

### III. Synchronous Blocking API

The Rust public API MUST use synchronous blocking calls that match the C++ driver's blocking semantics.

**Non-Negotiable Rules:**
- No async/await in the core driver API (blocking I/O is intentional)
- USB communication serialized via `Arc<Mutex<Driver>>`
- Async wrappers (if needed) use `tokio::task::spawn_blocking` in user code
- Inference operations block until hardware completion

**Rationale:** The USB transport and hardware pipeline are inherently synchronous. Forcing async would add complexity without benefit and hide the true cost of operations.

### IV. USB Device Lifecycle Management

USB device initialization, operation, and teardown MUST follow strict state transitions enforced by Rust's type system.

**Non-Negotiable Rules:**
- Use typestate pattern: `UninitializedDevice` → `OpenDevice` → `ClosedDevice`
- Opening a device consumes the uninitialized state and returns `Result<OpenDevice, String>`
- Only `OpenDevice` can register models and run inference
- Dropping `OpenDevice` automatically calls `Close()` via `Drop` impl
- DFU mode detection handled in `DriverFactory::CreateDriver` (C++ side)

**Rationale:** Prevents operations on closed devices, double-close, and resource leaks. Compile-time enforcement is safer than runtime checks.

### V. Test-First Hardware Integration

Hardware interaction code MUST be written test-first, with tests validated on real hardware before implementation.

**Non-Negotiable Rules:**
- Integration tests written BEFORE shim implementation
- Tests must pass on real USB Coral accelerator (LED blink verification, `lsusb` checks)
- Mock hardware via `libusb-testlib` for CI environments
- Test plan includes: device enumeration, model loading, single inference, error conditions
- Manual verification steps documented in test comments (e.g., "LED should blink 3 times")

**Rationale:** Hardware bugs are expensive to debug. Test-first ensures the shim contract is correct before writing glue code.

### VI. Memory Ownership Clarity

Ownership of buffers (model binaries, inference inputs/outputs) MUST be explicitly documented and enforced.

**Non-Negotiable Rules:**
- Model loading: Rust owns `Vec<u8>`, passes `&[u8]` to C++, C++ copies into `PackageReference`
- Inference input: Rust owns buffer, passes pointer + length, C++ reads synchronously
- Inference output: C++ writes into Rust-provided buffer, Rust retains ownership
- No C++ heap allocations that Rust must free (or vice versa)

**Rationale:** Mixed ownership leads to memory leaks or double-frees. Clear rules prevent accidents.

### VII. Error Propagation

All C++ errors MUST be converted to Rust `Result` types at the FFI boundary.

**Non-Negotiable Rules:**
- Phase 1: Extract `absl::Status::ToString()` and return `Result<T, String>`
- Shim functions return `bool` + out-parameter for error message
- Rust never panics on driver errors (use `Result` propagation)
- Critical errors (USB disconnect mid-inference) logged with context before returning `Err`

**Rationale:** Rust expects `Result` for recoverable errors. `absl::Status` is rich but not Rust-native; string extraction is pragmatic for Phase 1.

## FFI Architecture Constraints

**C++ Shim Responsibilities:**
- Wrap `darwinn::driver::Driver` and `darwinn::driver::PackageReference`
- Implement token management for registered models
- Convert `absl::Status` to C-compatible error codes + messages
- Provide C++ functions callable via `cxx::bridge`

**Rust Driver Responsibilities:**
- Parse `.tflite` files using `flatbuffers` crate
- Extract Edge TPU executable from custom operator payload
- Manage `Arc<Mutex<UniquePtr<DriverShim>>>` for thread-safety
- Expose safe Rust API with typestate pattern

**Build System (build.rs):**
- Compile DarwiNN C++ source files from vendored `libedgetpu` directory
- Link against `libusb-1.0`, `libabsl`, `libflatbuffers`
- Generate `cxx` bridge code
- Target: Linux x86_64 only (Phase 1)

## Testing Requirements

**Integration Test Coverage (Minimum):**
1. Device enumeration (finds USB Coral)
2. Device open/close lifecycle
3. Model loading (MobileNet SSD .tflite)
4. Single inference with known input → verify output shape
5. Power mode switching (`kMax` ↔ `kStd`)
6. Thermal state query
7. Error handling (invalid model, closed device, USB unplug)

**Manual Verification Steps:**
- LED blinks during `Open()`
- `lsusb` shows Coral in runtime mode (not DFU)
- `dmesg` shows no USB errors during operation

## Governance

**Constitution Authority:**
This constitution supersedes all implementation preferences. Violations require explicit justification in code comments and review approval.

**Amendment Process:**
- Major changes (e.g., switching from `cxx` to `bindgen`) require consensus and migration plan
- Minor clarifications can be proposed via PR
- Version bumps follow semver (MAJOR.MINOR.PATCH)

**Compliance Verification:**
- All PRs must reference constitution principles in review comments
- Complexity (e.g., adding async wrappers) justified in `plan.md` "Complexity Tracking" section
- Template updates required when principles change

**Version**: 1.0.0 | **Ratified**: 2025-12-18 | **Last Amended**: 2025-12-18
