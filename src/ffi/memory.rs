use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::ptr;

use crate::ffi::error::{CYT_TC_ERR_ALLOC, CYT_TC_ERR_NULL_PTR, CYT_TC_OK, clear_error, set_error};

pub(crate) unsafe fn write_string_out(s: &str, out: *mut *mut c_char) -> c_int {
    if out.is_null() {
        set_error("null pointer: out");
        return CYT_TC_ERR_NULL_PTR;
    }
    match CString::new(s) {
        Ok(cstr) => {
            unsafe { *out = cstr.into_raw() };
            clear_error();
            CYT_TC_OK
        }
        Err(e) => {
            set_error(&format!("string allocation failed: {e}"));
            unsafe { *out = ptr::null_mut() };
            CYT_TC_ERR_ALLOC
        }
    }
}

/// # Safety
///
/// `s` must be null or a pointer previously returned by a `cyt_tc_*` out-parameter.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_free_string(s: *mut c_char) {
    if !s.is_null() {
        let _ = CString::from_raw(s);
    }
}

/// # Safety
///
/// `out` must be a valid pointer to a `char*` that receives an allocated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_get_version(out: *mut *mut c_char) -> c_int {
    unsafe { write_string_out(env!("CARGO_PKG_VERSION"), out) }
}
