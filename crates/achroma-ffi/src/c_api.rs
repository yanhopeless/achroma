//! Stable C-ABI bridge (`achroma_ffi.dll` on Windows, `libachroma_ffi.a` on macOS).

use crate::controller::{AchromaController, ChartKind, UiCommand};
use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::sync::Mutex;

pub struct AchromaHandle {
    inner: Mutex<AchromaController>,
}

fn to_c_string(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("{}").expect("valid fallback"))
        .into_raw()
}

fn vec_to_raw_bytes(mut v: Vec<u8>, out_len: *mut usize) -> *mut u8 {
    v.shrink_to_fit();
    let len = v.len();
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    if !out_len.is_null() {
        // SAFETY: Caller supplies a valid writable pointer when requesting length.
        unsafe {
            *out_len = len;
        }
    }
    ptr
}

#[unsafe(no_mangle)]
pub extern "C" fn achroma_create() -> *mut AchromaHandle {
    Box::into_raw(Box::new(AchromaHandle {
        inner: Mutex::new(AchromaController::new()),
    }))
}

/// # Safety
/// `handle` must be null or a pointer returned by `achroma_create` not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_destroy(handle: *mut AchromaHandle) {
    if !handle.is_null() {
        // SAFETY: Pointer came from `Box::into_raw` in `achroma_create`.
        unsafe {
            drop(Box::from_raw(handle));
        }
    }
}

/// # Safety
/// `handle` must be a valid non-null pointer from `achroma_create`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_snapshot_json(handle: *mut AchromaHandle) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Valid handle provided by caller.
    let h = unsafe { &*handle };
    let Ok(ctrl) = h.inner.lock() else {
        return ptr::null_mut();
    };
    let json = serde_json::to_string(&ctrl.snapshot()).unwrap_or_else(|_| "{}".to_owned());
    to_c_string(json)
}

/// # Safety
/// `handle` must be valid and `cmd_json` must be a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_dispatch_json(
    handle: *mut AchromaHandle,
    cmd_json: *const c_char,
) -> *mut c_char {
    if handle.is_null() || cmd_json.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Caller guarantees valid pointers.
    let (h, raw) = unsafe { (&*handle, CStr::from_ptr(cmd_json)) };
    let Ok(text) = raw.to_str() else {
        return ptr::null_mut();
    };
    let Ok(mut ctrl) = h.inner.lock() else {
        return ptr::null_mut();
    };
    let snap = match serde_json::from_str::<UiCommand>(text) {
        Ok(cmd) => ctrl.dispatch(cmd),
        Err(_) => ctrl.snapshot(),
    };
    let json = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_owned());
    to_c_string(json)
}

/// # Safety
/// `handle` must be a valid pointer from `achroma_create`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_poll_job_json(handle: *mut AchromaHandle) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Valid handle.
    let h = unsafe { &*handle };
    let Ok(mut ctrl) = h.inner.lock() else {
        return ptr::null_mut();
    };
    ctrl.poll_live_job();
    let json = serde_json::to_string(&ctrl.snapshot()).unwrap_or_else(|_| "{}".to_owned());
    to_c_string(json)
}

/// # Safety
/// `handle` and `chart_kind` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_chart_json(
    handle: *mut AchromaHandle,
    chart_kind: *const c_char,
    width: f32,
    height: f32,
) -> *mut c_char {
    if handle.is_null() || chart_kind.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Caller guarantees valid pointers.
    let (h, raw) = unsafe { (&*handle, CStr::from_ptr(chart_kind)) };
    let Ok(kind_str) = raw.to_str() else {
        return ptr::null_mut();
    };
    let Some(kind) = ChartKind::parse_str(kind_str) else {
        return ptr::null_mut();
    };
    let Ok(ctrl) = h.inner.lock() else {
        return ptr::null_mut();
    };
    let dl = ctrl.build_chart(kind, width, height);
    let json = serde_json::to_string(&dl).unwrap_or_else(|_| "{}".to_owned());
    to_c_string(json)
}

/// # Safety
/// `handle` and `out_len` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_scanner_rgba(
    handle: *mut AchromaHandle,
    width: u32,
    height: u32,
    out_len: *mut usize,
) -> *mut u8 {
    if handle.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Valid handle.
    let h = unsafe { &*handle };
    let Ok(ctrl) = h.inner.lock() else {
        return ptr::null_mut();
    };
    let rgba = ctrl.render_scanner_rgba(width, height);
    vec_to_raw_bytes(rgba, out_len)
}

/// # Safety
/// `handle` and `out_len` must be valid pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_scanner_loupe_rgba(
    handle: *mut AchromaHandle,
    size: u32,
    out_len: *mut usize,
) -> *mut u8 {
    if handle.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: Valid handle.
    let h = unsafe { &*handle };
    let Ok(ctrl) = h.inner.lock() else {
        return ptr::null_mut();
    };
    let Some(rgba) = ctrl.render_scanner_loupe_rgba(size) else {
        if !out_len.is_null() {
            // SAFETY: Valid pointer.
            unsafe {
                *out_len = 0;
            }
        }
        return ptr::null_mut();
    };
    vec_to_raw_bytes(rgba, out_len)
}

/// # Safety
/// `ptr` must be null or returned by an `achroma_*_json` function.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: Returned from `CString::into_raw`.
        unsafe {
            drop(CString::from_raw(ptr));
        }
    }
}

/// # Safety
/// `ptr` and `len` must match a buffer returned by `achroma_scanner_*_rgba`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn achroma_free_bytes(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        // SAFETY: Shrunk-to-fit Vec allocated in `vec_to_raw_bytes`.
        unsafe {
            drop(Vec::from_raw_parts(ptr, len, len));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_abi_roundtrip_snapshot_dispatch_chart_and_rgba() {
        unsafe {
            let h = achroma_create();
            assert!(!h.is_null());

            let snap_ptr = achroma_snapshot_json(h);
            assert!(!snap_ptr.is_null());
            let snap_str = CStr::from_ptr(snap_ptr).to_str().unwrap().to_owned();
            achroma_free_string(snap_ptr);
            assert!(snap_str.contains("\"route\":\"display\""));

            let cmd = CString::new(r#"{"type":"navigate","route":"profiles"}"#).unwrap();
            let next_ptr = achroma_dispatch_json(h, cmd.as_ptr());
            let next_str = CStr::from_ptr(next_ptr).to_str().unwrap().to_owned();
            achroma_free_string(next_ptr);
            assert!(next_str.contains("\"route\":\"profiles\""));

            let kind = CString::new("profile_dual_cie").unwrap();
            let chart_ptr = achroma_chart_json(h, kind.as_ptr(), 300.0, 200.0);
            let chart_str = CStr::from_ptr(chart_ptr).to_str().unwrap().to_owned();
            achroma_free_string(chart_ptr);
            assert!(chart_str.contains("\"ops\""));

            let mut len = 0_usize;
            let rgba = achroma_scanner_rgba(h, 64, 48, &mut len);
            assert!(!rgba.is_null());
            assert_eq!(len, 64 * 48 * 4);
            achroma_free_bytes(rgba, len);

            achroma_destroy(h);
        }
    }
}
