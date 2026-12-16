// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The generated client-side bindings of the wlr layer-shell
//! protocol, `zwlr_layer_shell_v1` (v4) and `zwlr_layer_surface_v1`
//! (v4).
//!
//! The protocol XML is vendored at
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

use wayland_client;
use wayland_client::protocol::*;

// The cross-protocol import (see the module doc): the stable
// xdg-shell's xdg_popup, for the layer surface's get_popup request.
use wayland_protocols::xdg::shell::client::xdg_popup;

pub mod __interfaces {
    use wayland_client::protocol::__interfaces::*;
    use wayland_protocols::xdg::shell::client::__interfaces::*;
    wayland_scanner::generate_interfaces!("third_party/wlr-layer-shell-unstable-v1.xml");
}
use self::__interfaces::*;

wayland_scanner::generate_client_code!("third_party/wlr-layer-shell-unstable-v1.xml");
