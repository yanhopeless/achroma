//! Android JNI bridge consumed directly by Kotlin Jetpack Compose Material 3 (`dev.achroma.app.core.AchromaBridge`).

use crate::controller::{AchromaController, ChartKind, UiCommand};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jfloat, jint, jlong, jstring};
use std::sync::Mutex;

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    let boxed = Box::new(Mutex::new(AchromaController::new()));
    Box::into_raw(boxed) as jlong
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    if handle != 0 {
        // SAFETY: Handle came from `nativeCreate`.
        unsafe {
            drop(Box::from_raw(handle as *mut Mutex<AchromaController>));
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeSnapshotJson(
    env: JNIEnv,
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
    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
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
    let json = if handle != 0 {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .map(|mut c| {
                let snap = match serde_json::from_str::<UiCommand>(&input) {
                    Ok(cmd) => c.dispatch(cmd),
                    Err(_) => c.snapshot(),
                };
                serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_owned())
            })
            .unwrap_or_else(|| "{}".to_owned())
    } else {
        "{}".to_owned()
    };
    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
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
    let json = if handle != 0
        && let Some(kind) = ChartKind::parse_str(&kind_s)
    {
        // SAFETY: Valid handle.
        let mutex = unsafe { &*(handle as *const Mutex<AchromaController>) };
        mutex
            .lock()
            .ok()
            .and_then(|c| serde_json::to_string(&c.build_chart(kind, width, height)).ok())
            .unwrap_or_else(|| "{}".to_owned())
    } else {
        "{}".to_owned()
    };
    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeScannerRgba<'a>(
    env: JNIEnv<'a>,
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
            .map(|c| c.render_scanner_rgba(width.max(16) as u32, height.max(16) as u32))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    env.byte_array_from_slice(&bytes)
        .expect("allocate scanner RGBA byte array")
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeScannerLoupeRgba<'a>(
    env: JNIEnv<'a>,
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
            .and_then(|c| c.render_scanner_loupe_rgba(size.max(32) as u32))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    env.byte_array_from_slice(&bytes)
        .expect("allocate loupe RGBA byte array")
}
