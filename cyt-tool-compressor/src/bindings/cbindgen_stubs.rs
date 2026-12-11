//! C header stubs for cbindgen (`build.rs`); implementations are in `ffi/`.

use std::os::raw::{c_char, c_int};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_transform(
    protocol: *const c_char,
    request_json: *const c_char,
    options_json: *const c_char,
    out_body: *mut *mut c_char,
    out_report: *mut *mut c_char,
) -> c_int {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_free_string(s: *mut c_char) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_get_version(out: *mut *mut c_char) -> c_int {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_get_last_error() -> *const c_char {
    std::ptr::null()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_clear_error() {}
