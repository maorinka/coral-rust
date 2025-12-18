# Feature Specification: FFI Bridge and Driver Wrapper

**Feature Branch**: `001-ffi-bridge-driver`
**Created**: 2025-12-18
**Status**: Draft
**Input**: Build FFI bridge and driver wrapper for Edge TPU USB device

## User Scenarios & Testing

### User Story 1 - Device Discovery and Initialization (Priority: P1)

As a Rust developer, I need to enumerate available Edge TPU devices and initialize a connection so that I can verify hardware is present and functional.

**Why this priority**: This is the foundational capability. Without device discovery and initialization, no other operations are possible. This provides immediate feedback that the FFI bridge works and the USB device is accessible.

**Independent Test**: Can be fully tested by plugging in a USB Coral accelerator, running device enumeration, opening the device, and verifying the LED blinks. Delivers value by confirming the hardware setup is correct.

**Acceptance Scenarios**:

1. **Given** a USB Coral accelerator is connected, **When** the developer calls device enumeration, **Then** the system returns at least one device handle
2. **Given** a valid device handle, **When** the developer opens the device, **Then** the device LED blinks and the device enters ready state
3. **Given** an open device, **When** the developer closes the device, **Then** the device releases USB resources and can be reopened
4. **Given** no Coral device is connected, **When** the developer attempts enumeration, **Then** the system returns an empty list without panicking

---

### User Story 2 - Model Registration (Priority: P2)

As a Rust developer, I need to load a compiled Edge TPU model from a .tflite file so that I can prepare the hardware for inference.

**Why this priority**: Model loading is the second critical step. Once devices can be initialized, loading models proves the FFI can handle buffer transfers and the C++ driver accepts model binaries.

**Independent Test**: Can be tested by opening a device, loading a known-good .tflite file (MobileNet SSD), and verifying the system returns a valid model token without errors. Delivers value by confirming model preparation works.

**Acceptance Scenarios**:

1. **Given** an open device and a valid .tflite file path, **When** the developer registers the model, **Then** the system returns a model token
2. **Given** a registered model token, **When** the developer queries model metadata, **Then** the system returns input/output tensor shapes
3. **Given** a .tflite file without an Edge TPU custom op, **When** the developer attempts registration, **Then** the system returns a descriptive error
4. **Given** a corrupted .tflite file, **When** the developer attempts registration, **Then** the system returns an error without crashing

---

### User Story 3 - Single Inference Execution (Priority: P3)

As a Rust developer, I need to run inference on the Edge TPU with input data so that I can get predictions from the model.

**Why this priority**: This is the primary use case for the library. Once models can be loaded, executing inference proves the entire pipeline works end-to-end.

**Independent Test**: Can be tested by loading a model, providing a known input tensor, running inference, and verifying the output tensor shape and values are reasonable. Delivers the core value proposition.

**Acceptance Scenarios**:

1. **Given** a registered model and correctly-shaped input buffer, **When** the developer executes inference, **Then** the system returns output data matching the model's output tensor shape
2. **Given** inference is in progress, **When** execution completes, **Then** the calling thread unblocks and receives results
3. **Given** an input buffer with incorrect shape, **When** the developer attempts inference, **Then** the system returns a validation error before hardware execution
4. **Given** a USB device is unplugged during inference, **When** the hardware operation fails, **Then** the system returns an error indicating USB communication failure

---

### User Story 4 - Power Management and Telemetry (Priority: P4)

As a Rust developer, I need to control device power modes and query thermal state so that I can optimize performance and prevent overheating.

**Why this priority**: This is a quality-of-life feature. Inference works without it, but power tuning and temperature monitoring are important for production deployments.

**Independent Test**: Can be tested by setting power modes (Max/Standard), running inference workloads, and querying thermal state. Delivers value by enabling performance optimization.

**Acceptance Scenarios**:

1. **Given** an open device, **When** the developer sets power mode to Max, **Then** subsequent inferences run at maximum clock speed
2. **Given** an open device, **When** the developer queries thermal state, **Then** the system returns current temperature and throttle status
3. **Given** sustained inference load, **When** the device temperature rises, **Then** thermal queries reflect the changed state

---

### Edge Cases

- What happens when multiple devices are connected? System must enumerate all and allow opening each independently
- What happens when the same model is registered twice? System should either return the same token or create a separate instance
- What happens when inference is called with a closed device? System must return an error, not panic
- What happens when USB device is unplugged while device handle still exists? System must handle USB errors gracefully
- What happens when the .tflite file exists but is not readable? System must return file I/O error, not model parsing error
- What happens when input buffer is larger than expected? System should validate and reject before hardware submission

## Requirements

### Functional Requirements

- **FR-001**: System MUST enumerate all connected USB Coral Edge TPU devices
- **FR-002**: System MUST initialize a device connection using DriverFactory::CreateDriver from libedgetpu
- **FR-003**: System MUST detect and handle devices in DFU mode vs runtime mode
- **FR-004**: System MUST parse .tflite files using flatbuffers to extract metadata
- **FR-005**: System MUST extract Edge TPU executable blob from the custom operator in .tflite files
- **FR-006**: System MUST register model executables with the C++ driver and return opaque tokens
- **FR-007**: System MUST execute inference by passing input buffers and receiving output buffers
- **FR-008**: System MUST validate input buffer sizes match model expectations before execution
- **FR-009**: System MUST set device power mode (Max or Standard)
- **FR-010**: System MUST query device thermal state (temperature and throttle status)
- **FR-011**: System MUST close device connections and release USB resources
- **FR-012**: System MUST convert all C++ absl::Status errors to Rust Result types
- **FR-013**: System MUST prevent operations on closed devices using typestate pattern
- **FR-014**: System MUST serialize USB access using Mutex to prevent concurrent communication errors
- **FR-015**: System MUST automatically invalidate model tokens when device is closed

### Key Entities

- **EdgeTpuDevice**: Represents a physical USB Coral accelerator. States: Uninitialized, Open, Closed. Contains driver handle and device path.
- **ModelHandle**: Opaque token (uint64_t) representing a registered model executable. Valid only while device is open. Maps to PackageReference in C++.
- **InferenceRequest**: Input buffer with tensor data. Rust owns the buffer, passes slice to C++ synchronously.
- **InferenceResult**: Output buffer populated by C++. Rust pre-allocates buffer, C++ writes results.

## Success Criteria

### Measurable Outcomes

- **SC-001**: Developers can discover and open a USB Coral device in under 5 lines of Rust code
- **SC-002**: Model loading completes in under 500ms for a typical MobileNet SSD model
- **SC-003**: Single inference executes in under 10ms for a 224x224 image input
- **SC-004**: Zero memory leaks detected when running 1000 consecutive inference operations
- **SC-005**: Device LED provides visual confirmation of successful initialization
- **SC-006**: All FFI boundary crossings are type-safe (no raw pointer exposure to Rust API)
- **SC-007**: USB communication errors return descriptive error messages, not generic failures
- **SC-008**: Power mode switching takes effect on the next inference operation
