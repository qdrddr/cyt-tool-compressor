use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::Value;

use crate::ffi::error::{
    CYT_TC_ERR_INVALID_ARG, CYT_TC_ERR_INVALID_UTF8, CYT_TC_ERR_JSON, CYT_TC_ERR_NULL_PTR,
    CYT_TC_ERR_PANIC, set_error,
};
use crate::ffi::memory::write_string_out;
use crate::types::{Protocol, TransformOptions};
use crate::{protocol_from_str, transform};

fn c_str_to_str<'a>(ptr: *const c_char, name: &str) -> Result<&'a str, c_int> {
    if ptr.is_null() {
        set_error(&format!("null pointer: {name}"));
        return Err(CYT_TC_ERR_NULL_PTR);
    }
    let s = unsafe { CStr::from_ptr(ptr) };
    s.to_str().map_err(|e| {
        set_error(&format!("invalid UTF-8 in {name}: {e}"));
        CYT_TC_ERR_INVALID_UTF8
    })
}

fn parse_json_cstr(ptr: *const c_char, name: &str) -> Result<Value, c_int> {
    let s = c_str_to_str(ptr, name)?;
    serde_json::from_str(s).map_err(|e| {
        set_error(&format!("JSON parse error in {name}: {e}"));
        CYT_TC_ERR_JSON
    })
}

fn options_from_value(val: &Value) -> Result<TransformOptions, c_int> {
    serde_json::from_value(val.clone()).map_err(|e| {
        set_error(&format!("invalid transform options: {e}"));
        CYT_TC_ERR_JSON
    })
}

fn transform_inner(
    protocol: Protocol,
    body: &Value,
    options: &TransformOptions,
) -> Result<(String, String), String> {
    let result = transform(protocol, body, options).map_err(|e| e.to_string())?;
    let body_json = serde_json::to_string(&result.body).map_err(|e| e.to_string())?;
    let report_json = serde_json::to_string(&result.report).map_err(|e| e.to_string())?;
    Ok((body_json, report_json))
}

/// Transform an LLM request JSON body. Fills `out_body` and `out_report` with allocated JSON strings.
///
/// # Safety
///
/// String out-parameters must be freed with [`crate::ffi::cyt_tc_free_string`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_transform(
    protocol: *const c_char,
    request_json: *const c_char,
    options_json: *const c_char,
    out_body: *mut *mut c_char,
    out_report: *mut *mut c_char,
) -> c_int {
    let run = catch_unwind(AssertUnwindSafe(|| {
        if out_body.is_null() || out_report.is_null() {
            set_error("null pointer: out_body or out_report");
            return CYT_TC_ERR_NULL_PTR;
        }
        let protocol_label = match c_str_to_str(protocol, "protocol") {
            Ok(s) => s,
            Err(code) => return code,
        };
        let protocol = match protocol_from_str(protocol_label) {
            Ok(p) => p,
            Err(e) => {
                set_error(&e.to_string());
                return CYT_TC_ERR_INVALID_ARG;
            }
        };
        let body = match parse_json_cstr(request_json, "request_json") {
            Ok(v) => v,
            Err(code) => return code,
        };
        let options = if options_json.is_null() {
            TransformOptions::default()
        } else {
            match parse_json_cstr(options_json, "options_json") {
                Ok(v) => match options_from_value(&v) {
                    Ok(o) => o,
                    Err(code) => return code,
                },
                Err(code) => return code,
            }
        };
        match transform_inner(protocol, &body, &options) {
            Ok((body_s, report_s)) => {
                let code_body = unsafe { write_string_out(&body_s, out_body) };
                if code_body != crate::ffi::error::CYT_TC_OK {
                    return code_body;
                }
                unsafe { write_string_out(&report_s, out_report) }
            }
            Err(e) => {
                set_error(&e);
                CYT_TC_ERR_INVALID_ARG
            }
        }
    }));
    match run {
        Ok(code) => code,
        Err(_) => {
            set_error("internal panic");
            CYT_TC_ERR_PANIC
        }
    }
}
