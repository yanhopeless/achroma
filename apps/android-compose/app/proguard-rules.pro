# Keep JNI native bindings used by libachroma_ffi.so
-keep class dev.achroma.app.core.AchromaBridge {
    native <methods>;
    public static <fields>;
}
-keep class dev.achroma.app.core.AchromaSession { *; }
