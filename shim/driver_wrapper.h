// Internal C++ wrapper for darwinn::driver::Driver
// This header is NOT exposed to Rust - it's used internally by shim.cc

#pragma once

#include <cstdint>
#include <map>
#include <memory>
#include <atomic>

// Forward declarations for libedgetpu types
// Full includes will be added when linking against real libedgetpu
namespace darwinn {
namespace driver {
class Driver;
class PackageReference;
enum class PowerMode;
} // namespace driver
} // namespace darwinn

namespace coral {
namespace shim {

/// Internal wrapper class that manages darwinn::driver::Driver instance
/// and token-based model handle mapping
class DriverShim {
public:
    DriverShim();
    ~DriverShim();

    // Prevent copying
    DriverShim(const DriverShim&) = delete;
    DriverShim& operator=(const DriverShim&) = delete;

    // Device lifecycle (to be implemented in Phase 3)
    // bool open_device(const std::string& device_path, std::string& error_msg);
    // void close_device();

    // Model registration (to be implemented in Phase 4)
    // uint64_t register_model(const uint8_t* data, size_t len, std::string& error_msg);

    // Inference execution (to be implemented in Phase 5)
    // bool execute_inference(uint64_t model_token, const uint8_t* input, size_t input_len,
    //                       uint8_t* output, size_t output_len, std::string& error_msg);

    // Power management (to be implemented in Phase 6)
    // bool set_power_mode(int mode, std::string& error_msg);
    // bool get_thermal_state(float& temp, bool& throttling, std::string& error_msg);

private:
    // Driver instance (will be initialized when libedgetpu is linked)
    std::unique_ptr<darwinn::driver::Driver> driver_;

    // Token-based model handle storage
    std::map<uint64_t, std::unique_ptr<darwinn::driver::PackageReference>> model_map_;
    std::atomic<uint64_t> next_token_{1};

    // Helper to convert absl::Status to error string
    std::string status_to_string(const void* status);
};

} // namespace shim
} // namespace coral
