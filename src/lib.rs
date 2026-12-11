#![allow(clippy::module_name_repetitions)]

pub mod adapters;
pub mod engine;
pub mod inject;
pub mod pipeline;
pub mod query;
pub mod types;

#[cfg(feature = "ffi")]
pub mod bindings;

#[cfg(feature = "ffi")]
pub mod ffi;

#[cfg(feature = "python")]
pub mod python;

#[cfg(feature = "node")]
pub mod node;

pub use types::{
    InjectMode, Protocol, TransformError, TransformOptions, TransformReport, TransformResult,
    TransformStatus,
};

/// Rewrite an LLM request body to compress tool definitions.
///
/// # Errors
///
/// Returns [`TransformError`] when the protocol is invalid or transformation fails
/// with `pass_through_on_error` disabled.
pub fn transform(
    protocol: Protocol,
    body: &serde_json::Value,
    options: &TransformOptions,
) -> Result<TransformResult, TransformError> {
    let result = adapters::transform_body(protocol, body, options);
    if result.report.status == TransformStatus::Failed
        && !options.pass_through_on_error
        && result.report.error.is_some()
    {
        return Err(TransformError::Failed(
            result.report.error.clone().unwrap_or_default(),
        ));
    }
    Ok(result)
}

/// Parse protocol label from CLI / FFI (e.g. `anthropic/message`).
///
/// # Errors
///
/// Returns [`TransformError::InvalidProtocol`] when the label is unknown.
pub fn protocol_from_str(label: &str) -> Result<Protocol, TransformError> {
    Protocol::from_str_label(label).ok_or(TransformError::InvalidProtocol)
}
