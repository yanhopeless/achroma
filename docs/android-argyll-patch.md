# Android ArgyllCMS Core Isolation Guide (`argyll-android-core`, AGPL-3.0)

To preserve Achroma's Apache-2.0 license cleanly, the cross-compiled Android ArgyllCMS binaries and the `usbio.c` USB file-descriptor patch live in a separate AGPL-3.0 repository (`argyll-android-core`).

## Integration Contract

1. Android's `MainActivity.kt` requests USB Host permission via `UsbManager.requestPermission` and opens `UsbDeviceConnection`.
2. `conn.fileDescriptor` (a valid Linux USBFS POSIX fd) is passed into the native bridge alongside `vid`/`pid`.
3. Inside `argyll-android-core`, `spectro/usbio.c` accepts an env/flag-passed fd (`ARGYLL_ANDROID_USB_FD=<fd>`) and bypasses `/dev/bus/usb/...` path opening, executing standard USBFS `ioctl(fd, USBDEVFS_SUBMITURB, ...)` directly without root.
4. `colprof`, `targen`, `printtarg`, `chartread`, `spotread`, and `scanin` compile for `aarch64-linux-android` using Android NDK r27+ (`API >= 26`).
