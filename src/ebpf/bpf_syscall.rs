// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! Raw syscall helper for the fentry link lane — the one place aya's
//! typed API surface cannot reach.
//!
//! ## Why this module exists
//!
//! Aya's typed attach methods return links whose inner handles are
//! `pub(crate)` (`FEntryLink` wraps an `FdLink`), so from outside the
//! crate the link cannot be extracted to call its `pin()` method.
//! Without a pinned link, the attachment dies the moment the attach
//! process exits — and a persistent attachment IS the product here:
//! the tap must keep tapping after `sudo zenictra attach` returns.
//!
//! The lane mirrors aya's own shape exactly: `BPF_RAW_TRACEPOINT_OPEN`
//! with a NULL name (aya's `FEntry::attach` shape: the kernel routes
//! a tracing program with a null name to `bpf_tracing_prog_attach`,
//! which binds the link to the program's load-time `attach_btf_id`).
//! Kernel 5.5+, well inside the 6.6 floor. The lane ends with
//! `BPF_OBJ_PIN` — the pin file keeps the link alive in the kernel
//! even after all fds are closed and the process exits. Removing the
//! pin file detaches.

use std::io;
use std::os::fd::RawFd;

use super::loader::AttachError;

// Syscall constants (linux/bpf.h).

/// BPF syscall command: pin a bpf object to bpffs.
const BPF_OBJ_PIN: i32 = 6;
/// BPF syscall command: attach a tracing program (aya's FEntry shape).
const BPF_RAW_TRACEPOINT_OPEN: i32 = 17;

/// Attribute struct for `BPF_RAW_TRACEPOINT_OPEN`: the kernel's
/// `raw_tracepoint` member is `{ __aligned_u64 name; __u32 prog_fd; }`
/// — a NULL name with a tracing program routes to the tracing-link
/// path (aya's own `FEntry::attach` lane).
#[repr(C)]
#[derive(Default)]
struct RawTracepointOpenAttr {
    name: u64,
    prog_fd: u32,
    _pad: u32,
}

/// Attribute struct for `BPF_OBJ_PIN`.
#[repr(C)]
#[derive(Default)]
struct ObjPinAttr {
    pathname: u64,
    bpf_fd: u32,
    file_flags: u32,
}

/// Create the tracing link for an fentry program and pin it — the
/// whole attach, in two syscalls. The program must have been loaded
/// by aya's `FEntry::load` (which resolved the target's BTF id at
/// load time; the kernel binds the link to it here). On success the
/// caller owns nothing: the pin keeps the link (and the attachment)
/// alive in the kernel, and the raw link fd is closed here.
pub fn create_and_pin_fentry_link(prog_fd: RawFd, pin_path: &str) -> Result<(), AttachError> {
    // 1. The tracing link (aya's FEntry::attach shape: a raw
    //    tracepoint open with a NULL name routes tracing programs to
    //    the trampoline link).
    let attr = RawTracepointOpenAttr {
        name: 0, // NULL: not a raw tracepoint name — the tracing path
        prog_fd: prog_fd as u32,
        _pad: 0,
    };
    // SAFETY: the attr is a repr(C) RawTracepointOpenAttr whose layout
    // is the uapi attr head (name@0, prog_fd@8), the size passed is
    // the struct's own size, and nothing the kernel keeps points into
    // this stack frame.
    let link_fd = unsafe {
        libc::syscall(
            libc::SYS_bpf,
            BPF_RAW_TRACEPOINT_OPEN,
            &attr as *const RawTracepointOpenAttr,
            std::mem::size_of::<RawTracepointOpenAttr>(),
        )
    };
    if link_fd < 0 {
        return Err(AttachError::LinkFailed {
            errno: io::Error::last_os_error().raw_os_error().unwrap_or(0),
        });
    }
    let link_fd = link_fd as RawFd;

    // 2. Pin the link.
    let pinned = pin_object_fd(link_fd, pin_path);
    // The raw fd is owned nowhere: on pin success the bpffs file owns
    // the link; on failure it closes. Either way nothing leaks.
    // SAFETY: link_fd is a live bpf_link fd this function owns at
    // this point — the pin above either holds it in bpffs or failed
    // and the failure path returns; no other owner exists.
    unsafe { libc::close(link_fd) };
    pinned.map_err(|e| AttachError::PinFailed {
        path: format!("{pin_path} ({e})"),
    })
}

/// Pin one bpf object fd to `pathname` (the `BPF_OBJ_PIN` lane).
fn pin_object_fd(fd: RawFd, pathname: &str) -> Result<(), io::Error> {
    let path = std::ffi::CString::new(pathname).map_err(|e| {
        io::Error::other(format!(
            "the pin path {pathname:?} is not a valid C string: {e}"
        ))
    })?;
    let attr = ObjPinAttr {
        // The kernel reads the path during the syscall — a const
        // pointer is the exact contract; CString::as_mut_ptr is gone
        // from modern Rust for soundness reasons, and it was never
        // needed here (the kernel never writes through this pointer).
        pathname: path.as_ptr() as u64,
        bpf_fd: fd as u32,
        file_flags: 0,
    };
    // SAFETY: the attr is a repr(C) ObjPinAttr with the uapi field law
    // (pathname pointer, fd, flags), the size is the struct's own, and
    // the kernel copies the path by the pointer during the call —
    // nothing outlives the frame but the pinned bpffs file.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_bpf,
            BPF_OBJ_PIN,
            &attr as *const ObjPinAttr,
            std::mem::size_of::<ObjPinAttr>(),
        )
    };
    if rc < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
