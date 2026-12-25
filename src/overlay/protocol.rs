// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The generated client-side bindings of the vendored protocols:
//! the wlr layer-shell (`zwlr_layer_shell_v1` (v4) and
//! `zwlr_layer_surface_v1` (v4)) and the cursor-shape extension
//! (`wp_cursor_shape_manager_v1` and `wp_cursor_shape_device_v1`,
//! the finger-cursor lane night-cybergym-15).
//!
//! The layer-shell XML is vendored at
//! third_party/wlr-layer-shell-unstable-v1.xml (the wlr-protocols
//! master copy, the protocol KDE KWin implements) and the bindings
//! are generated at compile time by the same scanner macros the
//! wayland-client crate uses for its core protocol — no hand-written
//! wire code anywhere in this tree.
//!
//! One cross-protocol reference: the layer surface's `get_popup`
//! request names `xdg_popup`, an interface of the stable xdg-shell
//! protocol. The bindings are imported from the wayland-protocols
//! crate below (the same import mechanism its own protocol macro
//! uses), so the generated `super::xdg_popup` references resolve.
//!
//! The cursor-shape XML is vendored at
//! third_party/cursor-shape-v1.xml (the wayland-protocols master
//! copy) with the tablet-tool request REMOVED — zenictra binds no
//! tablet, and the stripped XML carries no cross-protocol
//! `zwp_tablet_tool_v2` reference, so the scanner needs no import
//! beyond the core `wl_pointer` the manager's get_pointer request
//! already names (the core protocol the wayland-client crate
//! generates). Compositors that do not implement the extension are
//! honest non-holders: the manager global simply does not bind, and
//! the cursor stays the compositor's own default — the lane
//! degrades to nothing, never a failure.

// The interface tables: one generation per protocol, each in its own
// module so the scanner's shared helpers (SyncWrapper, types_null)
// never collide — two macro invocations in ONE module would define
// them twice.
pub mod __interfaces {
    use wayland_client::protocol::__interfaces::*;
    use wayland_protocols::xdg::shell::client::__interfaces::*;
    /// The layer-shell's interface table.
    pub mod layer_shell {
        use super::*;
        wayland_scanner::generate_interfaces!("third_party/wlr-layer-shell-unstable-v1.xml");
    }
    /// The cursor-shape extension's interface table
    /// (night-cybergym-15, the finger-cursor lane).
    pub mod cursor_shape {
        use super::*;
        wayland_scanner::generate_interfaces!("third_party/cursor-shape-v1.xml");
    }
}

// The client code: one module per protocol, the same anti-collision
// law the interface tables ride (the scanner's generated code
// defines shared names per invocation).
/// The layer-shell's client bindings.
pub mod layer_shell {
    use super::__interfaces::layer_shell::*;
    use wayland_client;
    use wayland_client::protocol::*;
    // The cross-protocol import (see the module doc): the stable
    // xdg-shell's xdg_popup, for the layer surface's get_popup
    // request.
    use wayland_protocols::xdg::shell::client::xdg_popup;
    wayland_scanner::generate_client_code!("third_party/wlr-layer-shell-unstable-v1.xml");
}
/// The cursor-shape extension's client bindings
/// (night-cybergym-15, the finger-cursor lane).
pub mod cursor_shape {
    use super::__interfaces::cursor_shape::*;
    use wayland_client;
    use wayland_client::protocol::*;
    wayland_scanner::generate_client_code!("third_party/cursor-shape-v1.xml");
}

#[expect(
    unused_imports,
    reason = "the scene binds the manager through the module path once the lane lands"
)]
pub use cursor_shape::*;
pub use layer_shell::*;
