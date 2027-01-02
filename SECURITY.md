# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in Achroma (such as FFI memory safety issues, archive extraction traversal, CLI argument injection, or LAN server vulnerabilities), please report it privately via GitHub Security Advisories on the repository rather than opening a public issue.

We will acknowledge reports within 72 hours and coordinate a fix and disclosure timeline.

## Security Design & Hardening

- **FFI Memory Safety**: C-ABI entrypoints (`crates/achroma-ffi/src/c_api.rs`) wrap every boundary in `std::panic::catch_unwind`, validate null pointers and finite float arguments, and recover poisoned mutexes safely. Android JNI (`crates/achroma-ffi/src/android_jni.rs`) uses a safe `Arc<Mutex<AchromaController>>` handle registry with zero `unsafe` blocks.
- **Supply Chain Integrity**: Official ArgyllCMS 3.5.0 archive downloads (both in-app and in CI release workflows) verify pinned SHA-256 digests before extraction and fail closed if a digest is missing or mismatched.
- **Archive & Media Limits**: Archive extractors reject path traversal (`..`), absolute paths, symlinks, and Windows reserved filenames. `.colproj` ZIP extraction enforces decompression size caps (128 MiB total / 32 MiB per entry), and 16-bit TIFF decoding enforces file-size (128 MiB) and pixel-count (64 MP) caps.
- **External CLI Safety**: ArgyllCMS file stems and flag tokens are sanitized against leading `-` option injection and path separators.
- **LAN Wireless Patch Server**: HTTP request headers are size-bounded (8 KiB) with a bounded worker pool (16 concurrent clients). Non-loopback clients must supply the per-session random pairing token (`?token=...`) embedded in the pairing QR URL.
- **Report Safety**: CSV exports neutralize spreadsheet formula prefixes (`=`, `+`, `-`, `@`, `\t`), and HTML reports escape all untrusted fields.
