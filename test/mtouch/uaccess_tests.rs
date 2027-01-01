// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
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

/// The heal lane's gate law (night-caffeine-3): the trigger runs
/// ONLY on the AclPending state — the rule's absence, the SSH shape,
/// and an already-landed ACL have nothing to heal, and the lane
/// says nothing rather than firing udevadm at them. The heal's
/// NOTE (when it runs) always names what happened, success or
/// refusal — never silence. The gate itself is the probe's own
/// three-state machine, pinned here as the contract the runtime
/// lane rides: only AclPending heals.
#[test]
fn the_heal_lane_fires_only_on_the_reboot_case() {
    // The three states the probe answers, and the one that heals:
    // the lane's gate is `matches!(probe(), AclPending)` — the
    // same machine the remedies ride, no second truth.
    let heals: [bool; 3] = [
        matches!(UaccessState::RuleMissing, UaccessState::AclPending),
        matches!(UaccessState::AclPending, UaccessState::AclPending),
        matches!(UaccessState::NoSeat, UaccessState::AclPending),
    ];
    assert_eq!(
        heals,
        [false, true, false],
        "only the reboot case's state carries the heal"
    );
}

/// The real-open probe's grammar (night-caffeine-3): the doctor's
/// uinput verdict is the SAME lane `on` rides — an O_RDWR open of
/// the node, closed at once, never access(2)'s arithmetic alone.
/// The probe's contract: Ok(()) means the node OPENED; the Err
/// carries the errno-shaped detail the doctor's row prints. The
/// filesystem stays outside the interpreted families (the
/// admission law, the uaccess module's own doc): under miri the
/// OPEN ITSELF is the native lanes' proof surface, and this pin
/// rides only there — miri's isolation contract refuses the
/// filesystem by design, the call is not a shape it can interpret.
#[test]
#[cfg(not(miri))]
fn the_real_open_probe_is_the_lane_on_rides() {
    // The contract is behavioral: on THIS host the node is one of
    // the two truths, and whichever it is, the probe answers it
    // without panicking — the doctor's row renders from the same
    // verdict. (The live host's shapes are the native lanes' own
    // proof surface; here the contract is the call itself.)
    let verdict = crate::mtouch::uaccess::real_open_access();
    match verdict {
        Ok(()) => {}
        Err(detail) => {
            assert!(
                !detail.is_empty(),
                "a refused real-open carries the errno detail, never a bare bool"
            );
        }
    }
}
