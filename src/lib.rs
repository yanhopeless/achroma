//! Root `longbridge/nsh` crate mounting `achroma_ui::render_achroma_root`.

use nsh_core::prelude::*;

#[native_module("achroma/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// Root Achroma application component mounted on desktop and mobile hosts.
#[component]
pub fn App() -> impl IntoElement {
    achroma_ui::render_achroma_root()
}
