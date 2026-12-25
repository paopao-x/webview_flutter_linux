// Copyright 2026 The webview_flutter_linux authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

//! Native half of `webview_flutter_linux`.
//!
//! The library deliberately exposes a small C ABI rather than binding Dart to
//! Rust types. Dart creates a view through
//! `webview_flutter_linux_view_create`, retains the returned integer handle,
//! and supplies that handle to every later operation. The WPE module owns the
//! handle registry and the browser objects; the texture module owns the
//! Irondash registration and all EGL/GL state associated with a view.
//!
//! ## Threading model
//!
//! WPE and GLib objects are thread-affine and stay on Flutter's Linux platform
//! thread. Irondash asks for texture payloads on Flutter's raster thread, so
//! only the texture provider and its atomics/mutex-protected GL state cross the
//! thread boundary. Browser objects are never marked `Send` or `Sync`.
//!
//! ## ABI conventions
//!
//! Mutating functions return `0` on success and a negative status on failure.
//! Read-only accessors use zero as the invalid-handle/default value. Any ABI
//! shape change must increment `API_VERSION` and be mirrored in
//! `lib/src/native_frame_bindings.dart`.


#[cfg(target_os = "linux")]
mod linux_texture;
#[cfg(all(target_os = "linux", feature = "wpe-runtime"))]
mod system_clipboard;
#[cfg(all(target_os = "linux", feature = "wpe-runtime"))]
mod wpe_runtime;

const API_VERSION: u32 = 30;
/// Initial texture width used before WPE supplies its first buffer.
pub(crate) const WIDTH: usize = 800;
/// Initial texture height used before WPE supplies its first buffer.
pub(crate) const HEIGHT: usize = 450;
const BYTES_PER_PIXEL: usize = 4;
const MAX_DYNAMIC_FRAME_BYTE_LENGTH: usize = 512 * 1024 * 1024;

#[unsafe(no_mangle)]
/// Returns the native ABI version expected by the Dart bindings.
///
/// This call is handle-independent so Dart can reject an incompatible library
/// before allocating browser or graphics resources.
pub extern "C" fn webview_flutter_linux_api_version() -> u32 {
    API_VERSION
}

/// Calculates the byte length of an RGBA frame without integer overflow.
///
/// Zero-sized frames and allocations above 512 MiB are rejected. The same
/// guard protects initial fallback frames and later WPE-driven resizes.
pub(crate) fn checked_dynamic_frame_byte_length(width: u32, height: u32) -> Option<usize> {
    let width = usize::try_from(width).ok()?;
    let height = usize::try_from(height).ok()?;
    if width == 0 || height == 0 {
        return None;
    }
    let length = width.checked_mul(height)?.checked_mul(BYTES_PER_PIXEL)?;
    (length <= MAX_DYNAMIC_FRAME_BYTE_LENGTH).then_some(length)
}
