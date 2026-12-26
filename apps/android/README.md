# Achroma Android Host (`NshView`)

Android UI is rendered from the shared pure-Rust `achroma` crate embedded as `nsh.aar` (`NshView`).
This thin Android wrapper handles only OS-specific boundaries that cannot bypass Android's Java/Kotlin APIs:

1. **USB OTG Host (`UsbManager`)**: Declares `USB_DEVICE_ATTACHED` intent filters for supported VID/PIDs, requests runtime USB permission, and passes the raw POSIX file descriptor (`UsbDeviceConnection.fileDescriptor`) into the isolated AGPLv3 `argyll-android-core` binary/library.
2. **Storage Access Framework (SAF)**: Opens/saves `.colproj`, `.ti2`, `.ti3`, `.icc`, `.cube`, and 16-bit TIFF files without broad external storage permissions.
3. **Foreground Service**: Keeps long-running `colprof` builds and printer strip scanning sessions alive when backgrounded.

Packaging target (M3 / v0.4):

```sh
nsh package --target android
```
