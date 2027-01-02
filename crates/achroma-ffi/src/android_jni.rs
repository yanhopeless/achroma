//! Android JNI bridge consumed directly by Kotlin Jetpack Compose Material 3
//! (`dev.achroma.app.core.AchromaBridge`).
//!
//! Uses a safe `Arc<Mutex<AchromaController>>` handle registry (zero raw-pointer UAF across
//! concurrent `Dispatchers.IO` and `Activity.onDestroy()` threads) and `catch_unwind` boundaries.

use crate::controller::{AchromaController, ChartKind, UiCommand};
use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JObject, JString};
use jni::sys::{jfloat, jint, jlong, jstring};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

type HandleMap = Mutex<HashMap<jlong, Arc<Mutex<AchromaController>>>>;

fn registry() -> &'static HandleMap {
    static HANDLES: OnceLock<HandleMap> = OnceLock::new();
    HANDLES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn insert_controller(ctrl: AchromaController) -> jlong {
    static NEXT_ID: AtomicI64 = AtomicI64::new(1);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let mut map = registry().lock().unwrap_or_else(|p| p.into_inner());
    map.insert(id, Arc::new(Mutex::new(ctrl)));
    id
}

fn get_controller(handle: jlong) -> Option<Arc<Mutex<AchromaController>>> {
    if handle <= 0 {
        return None;
    }
    let map = registry().lock().unwrap_or_else(|p| p.into_inner());
    map.get(&handle).cloned()
}

fn remove_controller(handle: jlong) {
    if handle <= 0 {
        return;
    }
    let removed = {
        let mut map = registry().lock().unwrap_or_else(|p| p.into_inner());
        map.remove(&handle)
    };
    // Drop outside registry lock so concurrent lookups are never blocked during controller teardown.
    drop(removed);
}

fn sanitize_dim(val: jfloat, fallback: f32) -> f32 {
    if val.is_finite() {
        val.clamp(16.0, 4096.0)
    } else {
        fallback
    }
}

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
    catch_unwind(|| insert_controller(AchromaController::new())).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeCreateWithDataDir(
    mut env: JNIEnv,
    _class: JClass,
    data_dir: JString,
) -> jlong {
    catch_unwind(AssertUnwindSafe(|| {
        let dir_str: String = env
            .get_string(&data_dir)
            .map(Into::into)
            .unwrap_or_default();
        clear_pending_exception(&mut env);
        let override_dir = (!dir_str.is_empty()).then(|| PathBuf::from(&dir_str));
        insert_controller(AchromaController::new_with_data_dir(override_dir))
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    handle: jlong,
) {
    let _ = catch_unwind(|| remove_controller(handle));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeSnapshotJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let json = catch_unwind(AssertUnwindSafe(|| {
        get_controller(handle)
            .map(|arc| {
                let c = arc.lock().unwrap_or_else(|p| p.into_inner());
                serde_json::to_string(&c.snapshot()).unwrap_or_else(|_| "{}".to_owned())
            })
            .unwrap_or_else(|| "{}".to_owned())
    }))
    .unwrap_or_else(|_| "{}".to_owned());
    safe_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativePollJobJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
) -> jstring {
    let json = catch_unwind(AssertUnwindSafe(|| {
        get_controller(handle)
            .map(|arc| {
                let mut c = arc.lock().unwrap_or_else(|p| p.into_inner());
                c.poll_live_job();
                serde_json::to_string(&c.snapshot()).unwrap_or_else(|_| "{}".to_owned())
            })
            .unwrap_or_else(|| "{}".to_owned())
    }))
    .unwrap_or_else(|_| "{}".to_owned());
    safe_jstring(&mut env, &json)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeDispatchJson(
    mut env: JNIEnv,
    _class: JClass,
    handle: jlong,
    cmd_json: JString,
) -> jstring {
    let json = catch_unwind(AssertUnwindSafe(|| {
        let input: String = env
            .get_string(&cmd_json)
            .map(Into::into)
            .unwrap_or_default();
        clear_pending_exception(&mut env);
        get_controller(handle)
            .map(|arc| {
                let mut c = arc.lock().unwrap_or_else(|p| p.into_inner());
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
    }))
    .unwrap_or_else(|_| "{}".to_owned());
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
    let json = catch_unwind(AssertUnwindSafe(|| {
        let kind_s: String = env
            .get_string(&chart_kind)
            .map(Into::into)
            .unwrap_or_default();
        clear_pending_exception(&mut env);
        if let Some(kind) = ChartKind::parse_str(&kind_s)
            && let Some(arc) = get_controller(handle)
        {
            let c = arc.lock().unwrap_or_else(|p| p.into_inner());
            serde_json::to_string(&c.build_chart(
                kind,
                sanitize_dim(width, 320.0),
                sanitize_dim(height, 200.0),
            ))
            .unwrap_or_else(|_| "{}".to_owned())
        } else {
            "{}".to_owned()
        }
    }))
    .unwrap_or_else(|_| "{}".to_owned());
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
    let bytes = catch_unwind(AssertUnwindSafe(|| {
        get_controller(handle)
            .map(|arc| {
                let c = arc.lock().unwrap_or_else(|p| p.into_inner());
                c.render_scanner_rgba(width.clamp(16, 4096) as u32, height.clamp(16, 4096) as u32)
            })
            .unwrap_or_default()
    }))
    .unwrap_or_default();
    safe_byte_array(&mut env, &bytes)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_achroma_app_core_AchromaBridge_nativeScannerLoupeRgba<'a>(
    mut env: JNIEnv<'a>,
    _class: JClass<'a>,
    handle: jlong,
    size: jint,
) -> JByteArray<'a> {
    let bytes = catch_unwind(AssertUnwindSafe(|| {
        get_controller(handle)
            .and_then(|arc| {
                let c = arc.lock().unwrap_or_else(|p| p.into_inner());
                c.render_scanner_loupe_rgba(size.clamp(32, 1024) as u32)
            })
            .unwrap_or_default()
    }))
    .unwrap_or_default();
    safe_byte_array(&mut env, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_registry_prevents_use_after_free_under_concurrent_destroy() {
        let id = insert_controller(AchromaController::new());
        let in_flight = get_controller(id).expect("handle must exist");
        // Destroy handle while another thread still holds an Arc clone
        remove_controller(id);
        assert!(get_controller(id).is_none());
        // In-flight worker completes safely without UAF
        let snap = in_flight.lock().unwrap().snapshot();
        assert_eq!(snap.route, "display");
    }
}
