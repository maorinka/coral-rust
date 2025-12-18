//! Model loading and management

/// Opaque handle to a registered model
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModelHandle {
    pub(crate) token: u64,
}
