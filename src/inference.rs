//! Inference input and output types

/// Inference input wrapper
pub struct InferenceInput<'a> {
    pub data: &'a [u8],
    pub shape: Vec<usize>,
}

/// Inference output wrapper
pub struct InferenceOutput {
    pub data: Vec<u8>,
    pub shape: Vec<usize>,
}
