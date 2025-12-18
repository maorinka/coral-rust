//! Error types for Coral Edge TPU operations

use thiserror::Error;

/// Result type alias for EdgeTpuError
pub type Result<T> = std::result::Result<T, EdgeTpuError>;

/// Errors that can occur during Edge TPU operations
#[derive(Debug, Error)]
pub enum EdgeTpuError {
    #[error("Device not found")]
    DeviceNotFound,

    #[error("Device already open")]
    AlreadyOpen,

    #[error("USB communication error: {0}")]
    UsbError(String),

    #[error("Model loading failed: {0}")]
    ModelLoadError(String),

    #[error("Invalid model format: {0}")]
    InvalidModel(String),

    #[error("Inference failed: {0}")]
    InferenceError(String),

    #[error("Invalid buffer size: expected {expected}, got {actual}")]
    InvalidBufferSize { expected: usize, actual: usize },

    #[error("Device closed")]
    DeviceClosed,
}
