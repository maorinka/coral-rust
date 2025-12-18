# Tasks: FFI Bridge and Driver Wrapper

**Feature**: 001-ffi-bridge-driver
**Branch**: `001-ffi-bridge-driver`
**Input**: Design documents from `.specify/specs/001-ffi-bridge-driver/`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3, US4)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization, vendoring libedgetpu, and build system configuration

- [X] T001 Add libedgetpu as git submodule at vendor/libedgetpu
- [X] T002 Create Cargo.toml with dependencies: cxx 1.0, flatbuffers 24.0, thiserror 1.0
- [X] T003 [P] Add build dependencies: cc 1.0, cxx-build 1.0 in Cargo.toml
- [X] T004 Create build.rs with cxx-build configuration and libedgetpu source compilation
- [X] T005 [P] Create src/lib.rs as public API module root
- [X] T006 [P] Create shim/shim.h with cxx bridge declarations
- [X] T007 Verify build succeeds with empty shim and libedgetpu linkage

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core FFI infrastructure, error types, and base typestate types that ALL user stories depend on

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T008 Create src/error.rs with EdgeTpuError enum (DeviceNotFound, AlreadyOpen, UsbError, ModelLoadError, InvalidModel, InferenceError, InvalidBufferSize, DeviceClosed)
- [X] T009 [P] Define typestate markers in src/device.rs: Uninitialized, Open, Closed (zero-sized types)
- [X] T010 [P] Define ModelHandle struct in src/model.rs: Copy, Clone, PartialEq, Eq, Hash with u64 token field
- [X] T011 [P] Define PowerMode enum in src/device.rs: Max, Standard
- [X] T012 [P] Define ThermalState struct in src/device.rs with temperature_celsius: f32, is_throttling: bool
- [X] T013 Create EdgeTpuDevice<State> generic struct in src/device.rs with Arc<Mutex<UniquePtr<DriverShim>>>, device_path, PhantomData<State>
- [X] T014 [P] Create shim/driver_wrapper.h with DriverShim class declaration
- [X] T015 Implement DriverShim constructor in shim/shim.cc using darwinn::driver::DriverFactory::CreateDriver
- [X] T016 [P] Add cxx bridge in src/ffi.rs declaring all shim functions as extern "C++"
- [X] T017 Verify build succeeds with complete FFI infrastructure

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Device Discovery and Initialization (Priority: P1) 🎯 MVP

**Goal**: Enumerate USB Coral devices, open connections, verify LED blink, and close cleanly

**Independent Test**: Plug in USB Coral, run enumerate, open device, observe LED blink, close device

### Tests for User Story 1

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [X] T018 [P] [US1] Create tests/integration/device_lifecycle.rs with test_enumerate_no_panic
- [X] T019 [P] [US1] Add test_enumerate_finds_device in tests/integration/device_lifecycle.rs
- [X] T020 [P] [US1] Add test_open_device_led_blinks in tests/integration/device_lifecycle.rs
- [X] T021 [P] [US1] Add test_close_device_releases_resources in tests/integration/device_lifecycle.rs
- [X] T022 [P] [US1] Add test_open_already_open_fails in tests/integration/device_lifecycle.rs
- [X] T023 [P] [US1] Add test_drop_auto_closes in tests/integration/device_lifecycle.rs

### Implementation for User Story 1

- [ ] T024 [US1] Implement enumerate() function in src/device.rs using USB device enumeration via DriverFactory
- [ ] T025 [US1] Add create_driver() method to DriverShim in shim/shim.cc wrapping DriverFactory::CreateDriver
- [ ] T026 [US1] Add enumerate_devices() to shim API in shim/shim.cc returning Vec<String> of device paths
- [ ] T027 [US1] Implement EdgeTpuDevice<Uninitialized>::open(self) -> Result<EdgeTpuDevice<Open>> in src/device.rs
- [ ] T028 [US1] Add open_device() to DriverShim in shim/shim.cc calling driver->Open()
- [ ] T029 [US1] Implement EdgeTpuDevice<Open>::close(self) -> EdgeTpuDevice<Closed> in src/device.rs
- [ ] T030 [US1] Add close_device() to DriverShim in shim/shim.cc calling driver->Close()
- [ ] T031 [US1] Implement Drop for EdgeTpuDevice<Open> in src/device.rs calling close()
- [ ] T032 [US1] Add error conversion from absl::Status to rust::Result<T, String> in shim/shim.cc
- [ ] T033 [US1] Verify all US1 integration tests pass with real hardware

**Checkpoint**: At this point, User Story 1 should be fully functional - devices can be enumerated, opened, and closed

---

## Phase 4: User Story 2 - Model Registration (Priority: P2)

**Goal**: Load .tflite files, extract Edge TPU executable, register with driver, return model tokens

**Independent Test**: Open device, load MobileNet SSD .tflite, verify model token returned, verify no errors

### Tests for User Story 2

- [ ] T034 [P] [US2] Create tests/integration/model_loading.rs with test_load_valid_tflite
- [ ] T035 [P] [US2] Add test_load_missing_file in tests/integration/model_loading.rs
- [ ] T036 [P] [US2] Add test_load_corrupted_tflite in tests/integration/model_loading.rs
- [ ] T037 [P] [US2] Add test_load_missing_custom_op in tests/integration/model_loading.rs
- [ ] T038 [P] [US2] Add test_register_model_twice in tests/integration/model_loading.rs
- [ ] T039 [P] [US2] Copy tests/fixtures/mobilenet_ssd.tflite test model artifact

### Implementation for User Story 2

- [ ] T040 [P] [US2] Create src/model.rs with parse_tflite function using flatbuffers crate
- [ ] T041 [US2] Implement extract_tpu_executable in src/model.rs finding edgetpu-custom-op and extracting custom_options bytes
- [ ] T042 [US2] Add validation for Edge TPU custom op presence in src/model.rs
- [ ] T043 [US2] Implement EdgeTpuDevice<Open>::register_model(&mut self, path: &Path) -> Result<ModelHandle> in src/device.rs
- [ ] T044 [US2] Add register_model() to DriverShim in shim/shim.cc with std::map<uint64_t, PackageReference> storage
- [ ] T045 [US2] Implement atomic counter for token generation in shim/shim.cc
- [ ] T046 [US2] Add RegisterExecutable() call to driver in shim/shim.cc storing returned PackageReference
- [ ] T047 [US2] Return u64 token to Rust from register_model in shim/shim.cc
- [ ] T048 [US2] Add file I/O error handling in src/model.rs converting to EdgeTpuError::ModelLoadError
- [ ] T049 [US2] Add FlatBuffers parsing error handling in src/model.rs converting to EdgeTpuError::InvalidModel
- [ ] T050 [US2] Verify all US2 integration tests pass with real hardware

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently - models can be loaded

---

## Phase 5: User Story 3 - Single Inference Execution (Priority: P3)

**Goal**: Execute inference on Edge TPU with input buffers, receive output buffers, validate buffer sizes

**Independent Test**: Load model, provide 224x224 RGB image input, run inference, verify output shape matches model

### Tests for User Story 3

- [ ] T051 [P] [US3] Create tests/integration/inference.rs with test_execute_inference_success
- [ ] T052 [P] [US3] Add test_inference_blocking_completes in tests/integration/inference.rs
- [ ] T053 [P] [US3] Add test_inference_invalid_buffer_size in tests/integration/inference.rs
- [ ] T054 [P] [US3] Add test_inference_usb_error_handling in tests/integration/inference.rs
- [ ] T055 [P] [US3] Add test_inference_closed_device_fails in tests/integration/inference.rs

### Implementation for User Story 3

- [ ] T056 [P] [US3] Create src/inference.rs with InferenceInput struct containing data: &[u8], shape: Vec<usize>
- [ ] T057 [P] [US3] Create InferenceOutput struct in src/inference.rs with data: Vec<u8>, shape: Vec<usize>
- [ ] T058 [US3] Implement EdgeTpuDevice<Open>::execute_inference(&mut self, model: ModelHandle, input: &[u8]) -> Result<Vec<u8>> in src/device.rs
- [ ] T059 [US3] Add input buffer size validation in src/device.rs checking against model expectations
- [ ] T060 [US3] Add execute_inference() to DriverShim in shim/shim.cc looking up model by token
- [ ] T061 [US3] Call driver->Execute() in shim/shim.cc passing input rust::Slice and output rust::Slice
- [ ] T062 [US3] Pre-allocate output buffer in Rust based on model metadata in src/device.rs
- [ ] T063 [US3] Handle USB transfer errors in shim/shim.cc converting to EdgeTpuError::InferenceError
- [ ] T064 [US3] Add InvalidBufferSize error with expected/actual fields in src/error.rs
- [ ] T065 [US3] Verify Mutex serializes concurrent inference calls in integration tests
- [ ] T066 [US3] Verify all US3 integration tests pass with real hardware

**Checkpoint**: All core user stories (US1, US2, US3) should now be independently functional - full inference pipeline works

---

## Phase 6: User Story 4 - Power Management and Telemetry (Priority: P4)

**Goal**: Set device power modes (Max/Standard), query thermal state (temperature, throttling)

**Independent Test**: Set power mode to Max, run sustained inference, query thermal state, verify temperature reported

### Tests for User Story 4

- [ ] T067 [P] [US4] Create tests/integration/power_management.rs with test_set_power_mode_max
- [ ] T068 [P] [US4] Add test_set_power_mode_standard in tests/integration/power_management.rs
- [ ] T069 [P] [US4] Add test_get_thermal_state in tests/integration/power_management.rs
- [ ] T070 [P] [US4] Add test_thermal_state_reflects_load in tests/integration/power_management.rs
- [ ] T071 [P] [US4] Add test_power_mode_on_closed_device_fails in tests/integration/power_management.rs

### Implementation for User Story 4

- [ ] T072 [US4] Implement EdgeTpuDevice<Open>::set_power_mode(&mut self, mode: PowerMode) -> Result<()> in src/device.rs
- [ ] T073 [US4] Add set_power_mode() to DriverShim in shim/shim.cc calling driver->SetPowerMode()
- [ ] T074 [US4] Map PowerMode::Max to darwinn::driver::PowerMode::kMax in shim/shim.cc
- [ ] T075 [US4] Map PowerMode::Standard to darwinn::driver::PowerMode::kStandard in shim/shim.cc
- [ ] T076 [US4] Implement EdgeTpuDevice<Open>::get_thermal_state(&self) -> Result<ThermalState> in src/device.rs
- [ ] T077 [US4] Add get_thermal_state() to DriverShim in shim/shim.cc calling driver->GetThermalState()
- [ ] T078 [US4] Convert C++ thermal data to ThermalState struct in shim/shim.cc
- [ ] T079 [US4] Add USB error handling for power/thermal operations in shim/shim.cc
- [ ] T080 [US4] Verify all US4 integration tests pass with real hardware

**Checkpoint**: All user stories complete and independently functional

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Documentation, code cleanup, performance validation, and final polish

- [ ] T081 [P] Add module-level documentation comments in src/lib.rs
- [ ] T082 [P] Add function-level documentation comments for all public APIs in src/device.rs
- [ ] T083 [P] Add code examples in documentation comments in src/model.rs
- [ ] T084 [P] Update README.md with installation instructions and quickstart
- [ ] T085 Verify quickstart.md instructions work end-to-end
- [ ] T086 [P] Run cargo clippy and fix all warnings
- [ ] T087 [P] Run cargo fmt to format all Rust code
- [ ] T088 Add CI configuration (.github/workflows/ci.yml) with build, test, and clippy checks
- [ ] T089 Measure model loading performance (target: <500ms for MobileNet SSD)
- [ ] T090 Measure single inference performance (target: <10ms for 224x224 input)
- [ ] T091 Run memory leak detection (1000 consecutive inferences, verify no leaks)
- [ ] T092 Add SAFETY comments for all unsafe code blocks (if any)
- [ ] T093 Verify all absl::Status errors include descriptive messages
- [ ] T094 Test with multiple USB devices plugged in simultaneously
- [ ] T095 [P] Create CONTRIBUTING.md with development guidelines

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3-6)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order: US1 (P1) → US2 (P2) → US3 (P3) → US4 (P4)
- **Polish (Phase 7)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - Requires US1 (device must be open to register model)
- **User Story 3 (P3)**: Can start after Foundational (Phase 2) - Requires US1 (device open) and US2 (model registered)
- **User Story 4 (P4)**: Can start after Foundational (Phase 2) - Requires US1 (device open) but independent of US2/US3

### Within Each User Story

- Tests MUST be written and FAIL before implementation (Test-First principle)
- Test fixtures before test implementations
- Type definitions before implementations
- FFI shim methods before Rust wrapper methods
- Error handling after core implementation
- All tests pass before moving to next story

### Parallel Opportunities

**Phase 1 (Setup)**: T002 and T003, T005 and T006 can run in parallel

**Phase 2 (Foundational)**: T009, T010, T011, T012, T014, T016 can all run in parallel (different files)

**Phase 3 (US1) Tests**: T018-T023 can all run in parallel (different test functions)

**Phase 4 (US2) Tests**: T034-T038 can run in parallel, T039 is independent

**Phase 5 (US3) Tests**: T051-T055 can all run in parallel

**Phase 6 (US4) Tests**: T067-T071 can all run in parallel

**Phase 7 (Polish)**: T081-T084, T086-T087, T095 can all run in parallel

**Cross-Phase**: Once Foundational (Phase 2) completes, US1, US2, US3, US4 test writing can start in parallel

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (7 tasks)
2. Complete Phase 2: Foundational (10 tasks) - CRITICAL - blocks all stories
3. Complete Phase 3: User Story 1 (16 tasks)
4. **STOP and VALIDATE**: Test US1 independently with real hardware
5. Deliver MVP: Device enumeration, open, close working

### Incremental Delivery

1. Setup + Foundational (17 tasks) → Foundation ready
2. Add US1 (16 tasks) → Test independently → Deploy/Demo (MVP!)
3. Add US2 (17 tasks) → Test independently → Deploy/Demo (Model loading works)
4. Add US3 (16 tasks) → Test independently → Deploy/Demo (Full inference pipeline works)
5. Add US4 (14 tasks) → Test independently → Deploy/Demo (Power management complete)
6. Polish (15 tasks) → Production ready

### Parallel Team Strategy

With multiple developers after Foundational phase:

1. Team completes Setup + Foundational together (17 tasks)
2. Once Foundational is done:
   - Developer A: US1 tests + implementation (16 tasks)
   - Developer B: US2 tests (start with fixtures) (7 tasks initial)
   - Developer C: US4 tests (independent of US2/US3) (5 tasks initial)
3. US1 completes → Developer A moves to US3 (requires US1+US2)
4. US2 completes → Developer B implements US2 (10 tasks)
5. US3 implementation begins after US1+US2 complete
6. All developers on Polish phase at end

---

## Task Count Summary

- **Phase 1 (Setup)**: 7 tasks
- **Phase 2 (Foundational)**: 10 tasks
- **Phase 3 (US1)**: 16 tasks (6 tests + 10 implementation)
- **Phase 4 (US2)**: 17 tasks (6 tests + 11 implementation)
- **Phase 5 (US3)**: 16 tasks (5 tests + 11 implementation)
- **Phase 6 (US4)**: 14 tasks (5 tests + 9 implementation)
- **Phase 7 (Polish)**: 15 tasks

**Total**: 95 tasks

**MVP (Setup + Foundational + US1)**: 33 tasks

**Parallel Potential**: ~30 tasks can run in parallel at various stages

---

## Notes

- [P] tasks = different files, no dependencies, can run in parallel
- [Story] label (US1, US2, US3, US4) maps task to specific user story for traceability
- Each user story should be independently testable with real hardware
- Test-First: Verify tests fail before implementing (Constitution Principle V)
- Real hardware required: USB Coral accelerator must be plugged in for integration tests
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- USB errors must be handled gracefully (device unplug during operation)
- All absl::Status errors must convert to descriptive Rust error messages
- Zero memory leaks requirement verified in Phase 7
