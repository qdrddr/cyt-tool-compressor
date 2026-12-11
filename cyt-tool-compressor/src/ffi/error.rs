use std::cell::RefCell;
use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::ptr;

pub const CYT_TC_OK: c_int = 0;
pub const CYT_TC_ERR_NULL_PTR: c_int = -1;
pub const CYT_TC_ERR_INVALID_UTF8: c_int = -2;
pub const CYT_TC_ERR_JSON: c_int = -3;
pub const CYT_TC_ERR_ALLOC: c_int = -4;
pub const CYT_TC_ERR_PANIC: c_int = -7;
pub const CYT_TC_ERR_INVALID_ARG: c_int = -8;

thread_local! {
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

pub fn set_error(msg: &str) {
    LAST_ERROR.with(|e| {
        if let Ok(mut err) = e.try_borrow_mut() {
            *err = CString::new(msg).ok();
        }
    });
}

pub fn clear_error() {
    LAST_ERROR.with(|e| {
        if let Ok(mut err) = e.try_borrow_mut() {
            *err = None;
        }
    });
}

/// # Safety
///
/// No pointer arguments.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_get_last_error() -> *const c_char {
    LAST_ERROR.with(|e| {
        (*e.borrow())
            .as_ref()
            .map_or(ptr::null(), |cstr| cstr.as_ptr())
    })
}

/// # Safety
///
/// No pointer arguments.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cyt_tc_clear_error() {
    clear_error();
}
