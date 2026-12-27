// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The uaccess diagnosis' own pins: the three states' remedies and
//! notes are the words the owner reads when `on`, `doctor`, or
//! `setup` refuses — they are pinned pure here (no filesystem, no
//! probe), and the probe itself stays out of the interpreted
//! families by the admission law (its callers are runtime lanes,
//! never miri-executed tests).

use super::{MODULE_MISSING_REMEDY, TRIGGER_REMEDY, UaccessState, note, remedy};

/// The install recipe rides the RuleMissing remedy verbatim: the
/// rule file's own path, the reload, the trigger.
#[test]
fn rule_missing_remedy_names_the_install_recipe() {
    let text = remedy(UaccessState::RuleMissing);
    assert!(
        text.contains("install the udev uaccess rule"),
        "the missing-rule remedy opens with the install ask:\n{text}"
    );
    assert!(
        text.contains("scripts/package/60-zenictra-uinput.rules"),
        "the missing-rule remedy names the rule's source path:\n{text}"
    );
}

/// The reboot case's remedy carries the one-command trigger and the
/// no-reboot promise — the owner's bug report made actionable.
#[test]
fn acl_pending_remedy_names_the_one_command_trigger() {
    let text = remedy(UaccessState::AclPending);
    assert!(
        text.contains("the udev uaccess rule is installed"),
        "the reboot-case remedy opens with the installed-rule fact:\n{text}"
    );
    assert!(
        text.contains(TRIGGER_REMEDY),
        "the reboot-case remedy carries the exact trigger command:\n{text}"
    );
    assert!(
        text.contains("no reboot"),
        "the reboot-case remedy promises the no-reboot path:\n{text}"
    );
}

/// The SSH shape stays the designed refusal: the desktop session is
/// the remedy, never a group or a chmod.
#[test]
fn no_seat_remedy_names_the_designed_refusal() {
    let text = remedy(UaccessState::NoSeat);
    assert!(
        text.contains("no local seat"),
        "the no-seat remedy names the seat fact:\n{text}"
    );
    assert!(
        text.contains("by design"),
        "the no-seat remedy keeps the designed-refusal stance:\n{text}"
    );
}

/// The row notes ride one truth with the remedies: setup and doctor
/// render the same facts' shorter shape.
#[test]
fn notes_render_the_same_truth_shorter() {
    assert!(note(UaccessState::RuleMissing).contains("no uaccess rule is installed"));
    assert!(note(UaccessState::AclPending).contains(TRIGGER_REMEDY));
    assert!(note(UaccessState::NoSeat).contains("no local seat"));
}

/// The ENOENT remedy names the module, not the grant: a missing node
/// is a module question, not a permission one.
#[test]
fn module_missing_remedy_names_modprobe() {
    assert!(
        MODULE_MISSING_REMEDY.contains("modprobe uinput"),
        "the missing-node remedy loads the module:\n{MODULE_MISSING_REMEDY}"
    );
}
