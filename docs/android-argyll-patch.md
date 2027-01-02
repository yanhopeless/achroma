# Android ArgyllCMS Core Isolation Guide (`argyll-android-core`, AGPL-3.0)

To preserve Achroma's Apache-2.0 license cleanly, the cross-compiled Android ArgyllCMS binaries and the `usbio.c` USB file-descriptor patch live in a separate AGPL-3.0 repository (`argyll-android-core`).

## Integration Contract

1. Android's `MainActivity.kt` requests USB Host permission via `UsbManager.requestPermission` and opens `UsbDeviceConnection`.
2. `conn.fileDescriptor` (a valid Linux USBFS POSIX fd) is passed into the native bridge via `register_android_usb_fd` alongside `vid`, `pid`, and `device_name`.
3. Since v1.4.0, `AchromaController` automatically exports `ARGYLL_ANDROID_USB_FD=<fd>` in the child PTY process environment whenever spawning ArgyllCMS tools (`JobRunner::start_pty_with_env`).
4. Inside `argyll-android-core`, `spectro/usbio.c` reads `getenv("ARGYLL_ANDROID_USB_FD")` and bypasses `/dev/bus/usb/...` path opening, executing standard USBFS `ioctl(fd, USBDEVFS_SUBMITURB, ...)` directly without root.
5. `colprof`, `targen`, `printtarg`, `chartread`, `spotread`, and `scanin` compile for `aarch64-linux-android` using Android NDK r27+ (`API >= 26`).
