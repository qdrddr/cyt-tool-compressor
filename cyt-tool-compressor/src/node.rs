use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde_json::Value;

use crate::protocol_from_str;
use crate::types::TransformOptions;

#[napi(object)]
pub struct TransformOptionsJs {
    pub inject_mode: Option<String>,
    pub bm25_score_tool: Option<f64>,
    pub pass_through_on_error: Option<bool>,
}

fn options_from_js(opts: Option<TransformOptionsJs>) -> Result<TransformOptions> {
    let mut options = TransformOptions::default();
    let Some(opts) = opts else {
        return Ok(options);
    };
    if let Some(mode) = opts.inject_mode {
        options.inject_mode = match mode.as_str() {
            "user_message" => crate::types::InjectMode::UserMessage,
            "native_tools_only" => crate::types::InjectMode::NativeToolsOnly,
            other => {
                return Err(Error::from_reason(format!("unknown inject_mode: {other}")));
            }
        };
    }
    options.bm25_score_tool = opts.bm25_score_tool;
    if let Some(p) = opts.pass_through_on_error {
        options.pass_through_on_error = p;
    }
    Ok(options)
}

#[napi(object)]
pub struct TransformOutput {
    pub body: serde_json::Value,
    pub report: serde_json::Value,
}

#[napi(js_name = "transform")]
pub fn transform_request(
    protocol: String,
    body: serde_json::Value,
    options: Option<TransformOptionsJs>,
) -> Result<TransformOutput> {
    let protocol = protocol_from_str(&protocol).map_err(|e| Error::from_reason(e.to_string()))?;
    let options = options_from_js(options)?;
    let result = crate::transform(protocol, &body, &options)
        .map_err(|e| Error::from_reason(e.to_string()))?;
    let report: Value =
        serde_json::to_value(&result.report).map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(TransformOutput {
        body: result.body,
        report,
    })
}

#[napi]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
