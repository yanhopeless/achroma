//! Android JNI bridge consumed directly by Kotlin Jetpack Compose Material 3 (`dev.achroma.app.core.AchromaBridge`).

use crate::controller::{AchromaController, ChartKind, UiCommand};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JObject, JString};
use jni::sys::{jfloat, jint, jlong, jstring};
use std::path::PathBuf;
use std::sync::Mutex;

fn clear_pending_exception(env: &mut JNIEnv) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

fn safe_jstring(env: &mut JNIEnv, text: &str) -> jstring {
    clear_pending_exception(env);
    match env.new_string(text) {
        Ok(s) => s.into_raw(),
        Err(_) => {
            clear_pending_exception(env);
            std::ptr::null_mut()
        }
    }
}

fn safe_byte_array<'a>(env: &mut JNIEnv<'a>, bytes: &[u8]) -> JByteArray<'a> {
    clear_pending_exception(env);
    match env.byte_array_from_slice(bytes) {
        Ok(arr) => arr,
        Err(_) => {
            clear_pending_exception(env);
            JByteArray::from(JObject::null())
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    let boxed = Box::new(Mutex::new(AchromaController::new()));
    Box::into_raw(boxed) as jlong
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeCreateWithDataDir(
    mut env: JNIEnv,
    _class: JClass,
    data_dir: JString,
) -> jlong {
    let dir_str: String = env
        .get_string(&data_dir)
        .map(Into::into)
        .unwrap_or_default();
    clear_pending_exception(&mut env);
    let override_dir = (!dir_str.is_empty()).then(|| PathBuf::from(&dir_str));
    let boxed = Box::new(Mutex::new(AchromaController::new_with_data_dir(
        override_dir,
    )));
    Box::into_raw(boxed) as jlong
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle != 0 {
        // SAFETY: Handle came from `nativeCreate*`.
        unsafe {
            drop(Box::from_raw(handle as *mut Mutex<AchromaController>));
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeSnapshotJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let json = if handle != 0 {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .and_then(|c| serde_json::to_string(&c.snapshot()).ok())
            .unwrap_or_else(|| "{}".to_owned())
    } else {
        "{}".to_owned()
    };
    safe_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativePollJobJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let json = if handle != 0 {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .map(|mut c| {
                c.poll_live_job();
                serde_json::to_string(&c.snapshot()).unwrap_or_else(|_| "{}".to_owned())
            })
            .unwrap_or_else(|| "{}".to_owned())
    } else {
        "{}".to_owned()
    };
    safe_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeDispatchJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    cmd_json: JString,
) -> jstring {
    let input: String = env
        .get_string(&cmd_json)
        .map(Into::into)
        .unwrap_or_default();
    clear_pending_exception(&mut env);
    let json = if handle != 0 {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .map(|mut c| {
                let snap = match serde_json::from_str::<UiCommand>(&input) {
                    Ok(cmd) => c.dispatch(cmd),
                    Err(e) => {
                        c.record_dispatch_error(format!("Invalid command payload: {e}"));
                        c.snapshot()
                    }
                };
                serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_owned())
            })
            .unwrap_or_else(|| "{}".to_owned())
    } else {
        "{}".to_owned()
    };
    safe_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeChartJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    chart_kind: JString,
    width: jfloat,
    height: jfloat,
) -> jstring {
    let kind_s: String = env
        .get_string(&chart_kind)
        .map(Into::into)
        .unwrap_or_default();
    clear_pending_exception(&mut env);
    let json = if handle != 0
        && let Some(kind) = ChartKind::parse_str(&kind_s)
    {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .and_then(|c| {
                serde_json::to_string(&c.build_chart(
                    kind,
                    width.clamp(16.0, 4096.0),
                    height.clamp(16.0, 4096.0),
                ))
                .ok()
            })
            .unwrap_or_else(|| "{}".to_owned())
    } else {
        "{}".to_owned()
    };
    safe_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeScannerRgba<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass<'a>,
    handle: jlong,
    width: jint,
    height: jint,
) -> JByteArray<'a> {
    let bytes = if handle != 0 {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .map(|c| {
                c.render_scanner_rgba(width.clamp(16, 4096) as u32, height.clamp(16, 4096) as u32)
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    safe_byte_array(&mut env, &bytes)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeScannerLoupeRgba<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass<'a>,
    handle: jlong,
    size: jint,
) -> JByteArray<'a> {
    let bytes = if handle != 0 {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .and_then(|c| c.render_scanner_loupe_rgba(size.clamp(32, 1024) as u32))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    safe_byte_array(&mut env, &bytes)
}
