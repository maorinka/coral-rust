// C++ shim implementation for Coral Edge TPU FFI bridge
// This file implements the bridge functions declared in shim.h

#include "shim/shim.h"
#include "shim/driver_wrapper.h"
#include "coral-edge-tpu/src/ffi.rs.h"

namespace coral {
namespace shim {

// DriverShim implementation
DriverShim::DriverShim()
    : driver_(nullptr),
      next_token_(1) {
    // Driver will be initialized via DriverFactory::CreateDriver
    // in open_device() call (Phase 3 implementation)
    // This constructor just sets up the token counter
}

DriverShim::~DriverShim() {
    // Cleanup will be implemented in Phase 3
    // Will call driver_->Close() if driver_ is non-null
}

std::string DriverShim::status_to_string(const void* status) {
    // Placeholder for absl::Status::ToString() conversion
    // Will be implemented when libedgetpu is linked
    return "Status conversion not yet implemented";
}

// FFI bridge functions exposed to Rust

std::unique_ptr<DriverShim> new_driver_shim() {
    return std::make_unique<DriverShim>();
}

} // namespace shim
} // namespace coral
