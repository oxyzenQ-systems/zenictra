// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The player's ARROW lane (night-cybercryo-3, the 600-LOC split):
//! the arrow-key vocabulary moved whole from the lanes — the keycode
//! mapping, the echo arm/clear, the press and the release. One
//! concern one file.

use crate::ebpf::loader::control;
use crate::inject::Injector;
use aya::maps::{Array, MapData};

/// The arrow a bubble injects, as the kernel's key code — `None` for
/// a pointer bubble. Pure, the ABI translation living beside its
/// lane (the config names the semantics, the injector's constants
/// the codes).
pub(crate) fn arrow_code(inject: crate::config::BubbleInject) -> Option<u16> {
    use crate::config::BubbleInject as B;
    match inject {
        B::Pointer => None,
        B::ArrowUp => Some(crate::inject::KEY_UP),
        B::ArrowDown => Some(crate::inject::KEY_DOWN),
        B::ArrowLeft => Some(crate::inject::KEY_LEFT),
        B::ArrowRight => Some(crate::inject::KEY_RIGHT),
    }
}

/// Arm the echo-suppression slot for an arrow injection
/// (night-cybergym-3, the 50-key law): the tap probes
/// input_event(), and uinput's write path IS input_event()
/// (drivers/input/misc/uinput.c — the injected event re-enters the
/// probe), so the arrow we are about to inject would be observed,
/// published, and re-injected forever. The slot is armed BEFORE the
/// write — uinput calls input_event inside write(2), so the arm is
/// always visible to the probe — and cleared after
/// ([`arrow_echo_clear`]). Best-effort by design here: the startup
/// probe in `on` already refused the stale-pin shape (a control map
/// without the slot), so a failure at this depth is a transient
/// write hiccup that prints and plays on.
pub(crate) fn arrow_echo_arm(control: &mut Array<MapData, u32>, code: u16) {
    let armed = u32::from(code);
    if let Err(e) = control.set(control::ECHO_SUPPRESS, &armed, 0) {
        fail!("arming the arrow echo slot failed: {e}");
    }
}

/// Clear the echo-suppression slot after the injection's write
/// returned (see [`arrow_echo_arm`] for the law).
pub(crate) fn arrow_echo_clear(control: &mut Array<MapData, u32>) {
    let zero: u32 = 0;
    if let Err(e) = control.set(control::ECHO_SUPPRESS, &zero, 0) {
        fail!("clearing the arrow echo slot failed: {e}");
    }
}

/// Press one arrow key under the echo law (arm, write, clear).
/// The error type is the injector's own (its Display already names
/// the wire); the callers print it verbatim.
pub(crate) fn arrow_press(
    control: &mut Array<MapData, u32>,
    injector: &Injector,
    code: u16,
) -> Result<(), crate::inject::InjectError> {
    arrow_echo_arm(control, code);
    let outcome = injector.press_key(code);
    arrow_echo_clear(control);
    outcome
}

/// Release one arrow key under the echo law (arm, write, clear).
pub(crate) fn arrow_release(
    control: &mut Array<MapData, u32>,
    injector: &Injector,
    code: u16,
) -> Result<(), crate::inject::InjectError> {
    arrow_echo_arm(control, code);
    let outcome = injector.release_key(code);
    arrow_echo_clear(control);
    outcome
}
