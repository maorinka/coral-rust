# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**coral-rust-rewrite** is a Rust-native controller for the Google Coral Edge TPU using a "Grey Box" approach. We keep the low-level C++ DarwiNN driver code from google-coral/libedgetpu and rewrite the high-level application interface in Rust.

### Grey Box Architecture

- **KEEP (C++)**: DarwiNN protocol, low-level USB transport, firmware handshake
- **REWRITE (Rust)**: Application interface, runtime logic, model loading, error handling

### Phase 1 Scope

- **Platform**: Linux only
- **Bus**: USB only (PCIe deferred)
- **Model Loading**: Parse .tflite via `flatbuffers` crate, extract Edge TPU executable from custom op

## Technical Decisions

### Driver Architecture

- Use `darwinn::driver::DriverFactory::CreateDriver(options)` - not direct UsbDriver instantiation
- Factory handles USB device enumeration, DFU vs runtime mode detection

### FFI Bridge (cxx)

- C++ shim wraps internal driver objects into Rust-callable functions
- Shim maintains `std::map<uint64_t, PackageReference>` for registered models
- Token-based handles returned to Rust (atomic counter, not pointer addresses)

### Ownership Model

```rust
Arc<Mutex<cxx::UniquePtr<DriverShim>>>
```

- `UniquePtr`: Rust owns C++ object lifetime
- `Mutex`: Serialize access to USB communication
- `Arc`: Share between inference and telemetry threads

### Error Handling

- Phase 1: `Result<T, String>` - extract `absl::Status::ToString()` in shim
- Later: Upgrade to structured `EdgeTpuError` enum if needed

### API Style

- Synchronous blocking (matches C++ driver's blocking nature)
- Use `tokio::task::spawn_blocking` on Rust side for async needs

### Shim Layer Scope

- **Lifecycle**: `CreateDriver(options)`, `Open()`, `Close()`
- **Execution**: `RegisterExecutable(blob)` → token, `Execute(token, inputs)` → outputs
- **Configuration**: `SetPowerMode(kMax/kStd)`
- **Telemetry**: `GetThermalState()`

## Development Workflow (Spec-Kit)

This project uses GitHub's spec-kit for Specification-Driven Development.

### Slash Commands

| Command | Purpose |
|---------|---------|
| `/speckit.constitution` | Create/update project principles |
| `/speckit.specify <description>` | Create feature specification |
| `/speckit.clarify` | Clarify underspecified areas |
| `/speckit.plan <tech details>` | Create implementation plan |
| `/speckit.tasks` | Generate task breakdown |
| `/speckit.implement` | Execute implementation |
| `/speckit.analyze` | Cross-artifact consistency check |
| `/speckit.checklist <domain>` | Generate quality checklist |

### Workflow Order

1. `/speckit.constitution` - establish project principles (once)
2. `/speckit.specify` - define what to build (WHAT, not HOW)
3. `/speckit.clarify` - resolve ambiguities (optional)
4. `/speckit.plan` - technical implementation plan
5. `/speckit.tasks` - task breakdown
6. `/speckit.analyze` - validate consistency (optional)
7. `/speckit.implement` - execute tasks

### Directory Structure

```
.specify/
├── memory/
│   └── constitution.md          # Project principles
├── specs/
│   └── ###-feature-name/        # Feature specs (created by /speckit.specify)
│       ├── spec.md              # Feature specification
│       ├── plan.md              # Implementation plan
│       ├── tasks.md             # Task breakdown
│       ├── research.md          # Technical research
│       ├── data-model.md        # Data model
│       └── contracts/           # API contracts
├── scripts/                     # Workflow automation scripts
└── templates/                   # Document templates
```

## Build System (Future)

```toml
# Cargo.toml dependencies (planned)
[dependencies]
cxx = "1.0"
flatbuffers = "24.0"
thiserror = "1.0"

[build-dependencies]
cc = "1.0"
cxx-build = "1.0"
```

### System Dependencies (Linux)

```bash
apt install libusb-1.0-0-dev libflatbuffers-dev libabsl-dev
```

## Key Files (Planned)

```
src/
├── lib.rs              # Public API: EdgeTpu trait
├── driver.rs           # Driver wrapper
├── model.rs            # Model loading (flatbuffers parsing)
└── error.rs            # Error types

shim/
├── shim.h              # C++ bridge header
└── shim.cc             # C++ bridge implementation

build.rs                # Compile C++ shim and link
```

## Testing Strategy

- Basic: USB accelerator LED blinks / PCIe device found
- Integration: Load compiled .tflite, run inference, verify outputs
- Tools: `dmesg`, `lsusb` for hardware state verification
