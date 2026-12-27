//! Four genuinely distinct platform-native navigation shells wrapping the shared view layer.

pub mod android;
pub mod linux;
pub mod macos;
pub mod windows;

use crate::tokens::{PlatformKind, PlatformTokens};
use achroma_core::{AppState, Localizer, Route};
use achroma_hal::WaylandPatchHandle;
use achroma_net::WirelessPatchServer;
use nsh_core::prelude::*;

#[derive(Clone, Copy)]
pub struct RuntimeHandles {
    pub wireless: Stored<Option<WirelessPatchServer>>,
    pub wayland_patch: Stored<Option<WaylandPatchHandle>>,
}

pub fn render_platform_shell(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    tokens: PlatformTokens,
) -> impl IntoElement {
    let s = state.get();
    let loc = Localizer::new(s.locale);

    match tokens.platform {
        PlatformKind::WindowsFluent2 => {
            windows::render_windows_shell(state, handles, &s, &loc, tokens).into_element()
        }
        PlatformKind::MacOsHig => {
            macos::render_macos_shell(state, handles, &s, &loc, tokens).into_element()
        }
        PlatformKind::LinuxLibadwaita => {
            linux::render_linux_shell(state, handles, &s, &loc, tokens).into_element()
        }
        PlatformKind::AndroidPhoneM3 => {
            android::render_android_shell(state, handles, &s, &loc, tokens, false).into_element()
        }
        PlatformKind::AndroidTabletM3 => {
            android::render_android_shell(state, handles, &s, &loc, tokens, true).into_element()
        }
    }
}

pub(crate) fn route_title(route: Route, loc: &Localizer) -> String {
    match route {
        Route::Display => loc.text("nav-display"),
        Route::Printer => loc.text("nav-printer"),
        Route::Scanner => loc.text("nav-scanner"),
        Route::Spot => loc.text("nav-spot"),
        Route::Profiles => loc.text("nav-profiles"),
        Route::Instruments => loc.text("nav-instruments"),
        Route::Settings => loc.text("nav-settings"),
    }
}

pub(crate) fn neutral_mode_label(s: &AppState, loc: &Localizer) -> String {
    if s.neutral_gray_locked {
        loc.text("mode-neutral-gray")
    } else if s.effective_neutral_gray() {
        loc.text("mode-neutral-auto-active")
    } else {
        loc.text("mode-auto-native")
    }
}
