// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The grant's node lane (night-latenight-1): the root-only arm and
//! revoke over the node, the real-open verification, the
//! unprivileged refusal sentence, and the retired-plumbing detector.
//! Impure by contract — xattr syscalls and one fork — while every
//! judgment over an ACL's bytes stays in the pure sibling
//! [`super::grant`]. Runs inside `attach` and `detach` only.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use super::grant::{self as acl, RW, XATTR_C};

/// The node the injector and the touchscreen open — one path, two
/// devices, one grant: the C string the xattr(2) family and open(2)
/// take, with the str view derived from it.
pub(crate) const NODE_C: &core::ffi::CStr = c"/dev/uinput";
pub(crate) const NODE: &str = match NODE_C.to_str() {
    Ok(path) => path,
    Err(_) => panic!("an ASCII device path"),
};

/// What `attach` and `detach` report about the grant. The summary
/// line is the interface: every variant names the user it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GrantReport {
    /// The recipient is root — root opens the node itself; no entry
    /// is written for uid 0, ever.
    RootNeedsNone,
    /// The uid holds rw on the node; `changed` says whether this
    /// run wrote the entry or found it standing.
    Armed {
        name: String,
        uid: u32,
        changed: bool,
    },
    /// The uid's entry is gone.
    Revoked { name: String, uid: u32 },
    /// The uid held no entry — the revoke is idempotent.
    NothingToRevoke { name: String, uid: u32 },
}

impl core::fmt::Display for GrantReport {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            GrantReport::RootNeedsNone => {
                write!(f, "uinput grant: none needed — root opens {NODE} itself")
            }
            GrantReport::Armed {
                name,
                uid,
                changed: true,
            } => write!(
                f,
                "uinput grant: {name} (uid {uid}) holds rw on {NODE} — verified by a real \
                 open as that user"
            ),
            GrantReport::Armed {
                name,
                uid,
                changed: false,
            } => write!(
                f,
                "uinput grant: already armed for {name} (uid {uid}) — re-verified by a real \
                 open as that user"
            ),
            GrantReport::Revoked { name, uid } => write!(
                f,
                "uinput grant: revoked for {name} (uid {uid}) — {NODE} is theirs no more"
            ),
            GrantReport::NothingToRevoke { name, uid } => write!(
                f,
                "uinput grant: {name} (uid {uid}) holds no entry on {NODE} — nothing to revoke"
            ),
        }
    }
}

/// Every classified failure of the grant lane. Nothing here is
/// retried or masked; `attach` prints the line and decides the exit.
#[derive(Debug)]
pub(crate) enum GrantError {
    /// The node does not exist — the uinput module is not loaded.
    NodeMissing,
    /// The node's metadata or stored ACL could not be read.
    NodeUnreadable(String),
    /// The stored ACL is one this build refuses to interpret — it is
    /// left untouched rather than overwritten blind.
    AclRefused(&'static str),
    /// The write (or the revoke's chmod) failed.
    WriteFailed(String),
    /// The node did not keep the bytes it accepted.
    ReadBackMismatch,
    /// The grant stands on the node, yet the user's real open was
    /// refused — something above the file permissions said no.
    RealOpen { name: String, detail: String },
    /// The verification child could not be forked or reaped.
    Spawn(String),
}

impl core::fmt::Display for GrantError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            GrantError::NodeMissing => write!(
                f,
                "{NODE} does not exist — the kernel's uinput module is not loaded: sudo \
                 modprobe uinput (or the kernel lacks CONFIG_UINPUT); `zenictra on` refuses \
                 until the node exists"
            ),
            GrantError::NodeUnreadable(detail) => {
                write!(f, "{NODE} could not be read: {detail}")
            }
            GrantError::AclRefused(why) => write!(
                f,
                "{NODE} carries an ACL this build refuses to interpret ({why}) — it is left \
                 untouched; clear it by hand (sudo setfacl -b {NODE}) and re-run attach"
            ),
            GrantError::WriteFailed(detail) => write!(
                f,
                "the grant could not be written to {NODE}: {detail} — a filesystem without \
                 ACL support, or a locked-down node; `sudo zenictra on` still works"
            ),
            GrantError::ReadBackMismatch => write!(
                f,
                "{NODE} did not keep the grant it accepted — the node's filesystem stores \
                 ACLs differently; `sudo zenictra on` still works"
            ),
            GrantError::RealOpen { name, detail } => write!(
                f,
                "the grant stands on {NODE}, yet {name} cannot open it ({detail}) — a \
                 security module above the file permissions (SELinux, AppArmor) refuses the \
                 node; `sudo zenictra on` still works"
            ),
            GrantError::Spawn(detail) => {
                write!(f, "the grant's verification child could not run: {detail}")
            }
        }
    }
}

/// Arm the grant for `user`: read the node's ACL (or its mode when it
/// carries none), upsert the user's rw entry, write, read back, and
/// prove it with a real open AS that user. Root only — the caller is
/// `attach`.
pub(crate) fn arm(user: &nix::unistd::User) -> Result<GrantReport, GrantError> {
    let uid = u32::from(user.uid);
    if uid == 0 {
        return Ok(GrantReport::RootNeedsNone);
    }
    let current = read_acl()?;
    let next = acl::upsert(&current, uid, RW);
    let changed = next != current;
    if changed {
        write_acl(NODE_C, &next)?;
    }
    // The read-back is byte-exact: the node must hold exactly the
    // ACL this run decided (written now, or found standing).
    if read_acl()? != next {
        return Err(GrantError::ReadBackMismatch);
    }
    verify_as(user).map_err(|detail| GrantError::RealOpen {
        name: user.name.clone(),
        detail,
    })?;
    Ok(GrantReport::Armed {
        name: user.name.clone(),
        uid,
        changed,
    })
}

/// Revoke the grant for `user`: drop the entry; when nothing named
/// remains, remove the stored ACL and restore the mode's group bits.
/// Root only — the caller is `detach`.
pub(crate) fn revoke(user: &nix::unistd::User) -> Result<GrantReport, GrantError> {
    let uid = u32::from(user.uid);
    let nothing = || GrantReport::NothingToRevoke {
        name: user.name.clone(),
        uid,
    };
    if uid == 0 {
        return Ok(GrantReport::RootNeedsNone);
    }
    let Some(blob) = read_stored(NODE_C)? else {
        return Ok(nothing());
    };
    let current = acl::parse(&blob).map_err(GrantError::AclRefused)?;
    let Some(next) = acl::remove(&current, uid) else {
        return Ok(nothing());
    };
    match acl::equiv_mode(&next) {
        Some(mode) => {
            remove_stored(NODE_C)?;
            // While the ACL lived, the inode's group bits showed the
            // MASK; with the ACL gone they are the group entry's
            // rights again — restored to what the entry carried.
            let now = std::fs::metadata(NODE)
                .map_err(|e| GrantError::NodeUnreadable(e.to_string()))?
                .permissions()
                .mode()
                & 0o777;
            if now != mode {
                std::fs::set_permissions(NODE, std::fs::Permissions::from_mode(mode))
                    .map_err(|e| GrantError::WriteFailed(e.to_string()))?;
            }
            if read_stored(NODE_C)?.is_some() {
                return Err(GrantError::ReadBackMismatch);
            }
        }
        None => {
            write_acl(NODE_C, &next)?;
            let Some(blob) = read_stored(NODE_C)? else {
                return Err(GrantError::ReadBackMismatch);
            };
            if acl::parse(&blob).map_err(GrantError::AclRefused)? != next {
                return Err(GrantError::ReadBackMismatch);
            }
        }
    }
    Ok(GrantReport::Revoked {
        name: user.name.clone(),
        uid,
    })
}

/// The node's ACL as this lane reasons over it: the stored record,
/// or — when the node carries none — the three entries its mode
/// means.
fn read_acl() -> Result<Vec<acl::Entry>, GrantError> {
    match read_stored(NODE_C)? {
        Some(blob) => acl::parse(&blob).map_err(GrantError::AclRefused),
        None => {
            let mode = std::fs::metadata(NODE)
                .map_err(|e| match e.kind() {
                    std::io::ErrorKind::NotFound => GrantError::NodeMissing,
                    _ => GrantError::NodeUnreadable(e.to_string()),
                })?
                .permissions()
                .mode()
                & 0o777;
            Ok(acl::from_mode(mode))
        }
    }
}

/// Write the record the kernel will validate on arrival.
fn write_acl(path: &core::ffi::CStr, entries: &[acl::Entry]) -> Result<(), GrantError> {
    let blob = acl::encode(entries);
    // SAFETY: setxattr(2) of the encoded record on the fixed node
    // path (the C-string literals carry their own NUL); no flags, so
    // an existing record is replaced whole.
    let rc = unsafe {
        libc::setxattr(
            path.as_ptr(),
            XATTR_C.as_ptr(),
            blob.as_ptr().cast(),
            blob.len(),
            0,
        )
    };
    if rc < 0 {
        return Err(GrantError::WriteFailed(
            std::io::Error::last_os_error().to_string(),
        ));
    }
    Ok(())
}

/// The stored record: `Ok(None)` when the node carries no ACL
/// (ENODATA) or no node exists at all (a revoke finds nothing).
fn read_stored(path: &core::ffi::CStr) -> Result<Option<Vec<u8>>, GrantError> {
    // SAFETY: the sizing call — a NULL buffer with a live length
    // pointer — then the read into a buffer of that length.
    let (need, errno) = unsafe {
        let need = libc::getxattr(path.as_ptr(), XATTR_C.as_ptr(), std::ptr::null_mut(), 0);
        (need, std::io::Error::last_os_error())
    };
    if need < 0 {
        return match errno.raw_os_error() {
            Some(libc::ENODATA) => Ok(None),
            _ if errno.kind() == std::io::ErrorKind::NotFound => Ok(None),
            _ => Err(GrantError::NodeUnreadable(errno.to_string())),
        };
    }
    let mut blob = vec![0u8; need as usize];
    // SAFETY: the read into the sized buffer.
    let got = unsafe {
        libc::getxattr(
            path.as_ptr(),
            XATTR_C.as_ptr(),
            blob.as_mut_ptr().cast(),
            blob.len(),
        )
    };
    if got < 0 {
        return Err(GrantError::NodeUnreadable(
            std::io::Error::last_os_error().to_string(),
        ));
    }
    blob.truncate(got as usize);
    Ok(Some(blob))
}

/// Remove the stored record (the revoke's collapse to a plain mode).
fn remove_stored(path: &core::ffi::CStr) -> Result<(), GrantError> {
    // SAFETY: removexattr(2) of the ACL record on the fixed node.
    let rc = unsafe { libc::removexattr(path.as_ptr(), XATTR_C.as_ptr()) };
    if rc < 0 {
        return Err(GrantError::WriteFailed(
            std::io::Error::last_os_error().to_string(),
        ));
    }
    Ok(())
}

/// Open the node AS `user` — the kernel's own permission arithmetic
/// for exactly that identity, in a forked child so the parent's root
/// identity is never touched. The child takes the user's uid, primary
/// gid and supplementary groups (resolved in the parent — the child
/// only makes syscalls), then opens the node the way `on` does.
/// `Ok(())` is the proof; the `Err` text names the refusal's shape.
fn verify_as(user: &nix::unistd::User) -> Result<(), String> {
    let uid = libc::uid_t::from(u32::from(user.uid));
    let gid = libc::gid_t::from(u32::from(user.gid));
    // The supplementary groups, resolved in the parent (the child
    // only makes syscalls). /etc/group is read directly — the way
    // the shipped musl binary resolves them — never through NSS: a
    // glibc NSS module may open a socket (libnss_systemd's userdb)
    // inside the root verb, and attach's syscall contract has no
    // socket in it. An unreadable file keeps the primary gid alone,
    // the stricter identity.
    let mut groups = vec![gid];
    for extra in supplementary_groups(&user.name) {
        if !groups.contains(&extra) {
            groups.push(extra);
        }
    }
    let groups_ptr = groups.as_mut_ptr();
    let groups_len = groups.len();

    // SAFETY: fork(2) in a single-threaded CLI at the end of attach;
    // the child runs only the async-signal-safe calls spelled below
    // and leaves through _exit(2) — no Rust destructor, no flush.
    let pid = unsafe { libc::fork() };
    match pid {
        -1 => Err(format!("fork failed: {}", std::io::Error::last_os_error())),
        0 => {
            // SAFETY: the identity ladder the hand-over unit spelled
            // as setpriv(1): drop root's groups, take the user's,
            // then the gid and the uid. A setfsuid(2) from 0 to a
            // nonzero id clears CAP_DAC_OVERRIDE and its kin from the
            // EFFECTIVE set (capabilities(7)), so the open below is
            // decided by the node's own permission arithmetic for
            // that user — the same arithmetic `on` rides.
            unsafe {
                libc::setgroups(0, std::ptr::null());
                libc::setgroups(groups_len, groups_ptr);
                libc::setfsgid(gid);
                libc::setfsuid(uid);
                // setfsuid answers the PREVIOUS fsuid: a second call
                // returning the target proves the first one landed.
                if libc::setfsuid(uid) as libc::uid_t != uid {
                    libc::_exit(255);
                }
                let fd = libc::open(NODE_C.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC);
                if fd < 0 {
                    let errno = std::io::Error::last_os_error()
                        .raw_os_error()
                        .unwrap_or(libc::EIO);
                    libc::_exit(errno);
                }
                libc::close(fd);
                libc::_exit(0);
            }
        }
        pid => {
            let mut status: libc::c_int = 0;
            // SAFETY: waitpid(2) on the child forked above.
            let waited = unsafe { libc::waitpid(pid, &mut status, 0) };
            if waited != pid || !libc::WIFEXITED(status) {
                return Err("the verification child died before answering".to_string());
            }
            match libc::WEXITSTATUS(status) {
                0 => Ok(()),
                255 => Err("the identity switch to that user was refused".to_string()),
                code => Err(std::io::Error::from_raw_os_error(code).to_string()),
            }
        }
    }
}

/// Why the node refused the doctor's open — the three live shapes
/// `on` can meet, each with its own remedy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NodeRefusal {
    /// No node: the uinput module is not loaded.
    Missing(String),
    /// The node is there and this user holds no grant.
    Denied(String),
    /// Any other errno shape, named as it came.
    Other(String),
}

impl NodeRefusal {
    /// The errno-shaped detail.
    pub(crate) fn detail(&self) -> &str {
        match self {
            NodeRefusal::Missing(d) | NodeRefusal::Denied(d) | NodeRefusal::Other(d) => d,
        }
    }
}

/// Classify an open refusal by its shape — pure.
pub(crate) fn classify(error: &std::io::Error) -> NodeRefusal {
    let detail = error.to_string();
    match error.kind() {
        std::io::ErrorKind::NotFound => NodeRefusal::Missing(detail),
        std::io::ErrorKind::PermissionDenied => NodeRefusal::Denied(detail),
        _ => NodeRefusal::Other(detail),
    }
}

/// The doctor's real-open probe (read-only in effect): open the
/// node the way `on` does — O_RDWR, no O_CREAT, closed at once — and
/// classify a refusal by its shape. The open IS the fact `on`
/// rides; no ACL text is ever parsed to guess it.
pub(crate) fn probe_open() -> Result<(), NodeRefusal> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(NODE)
        .map(|_node| ())
        .map_err(|e| classify(&e))
}

/// The user's supplementary groups as `/etc/group` names them — the
/// pure parser over the file's text: one line per group
/// (`name:passwd:gid:members`), a gid joins when the user stands in
/// the comma-separated member list. Comments and malformed lines are
/// skipped; the primary gid is not this function's to add.
pub(crate) fn groups_in(group_file: &str, user: &str) -> Vec<libc::gid_t> {
    group_file
        .lines()
        .filter_map(|line| {
            let mut fields = line.split(':');
            let gid = fields.nth(2)?.trim().parse::<libc::gid_t>().ok()?;
            let members = fields.next()?;
            members
                .split(',')
                .any(|member| member.trim() == user)
                .then_some(gid)
        })
        .collect()
}

/// The live `/etc/group` read behind [`groups_in`]; empty when the
/// file cannot be read.
fn supplementary_groups(user: &str) -> Vec<libc::gid_t> {
    std::fs::read_to_string("/etc/group")
        .map(|text| groups_in(&text, user))
        .unwrap_or_default()
}

/// The unprivileged refusal sentence — the one line `on` prints when
/// the node refuses its open. Pure: the error shape names the state,
/// the state names the one command that fixes it.
pub(crate) fn refusal(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => format!(
            "{error} — this user holds no grant on the node; `sudo zenictra attach` plants \
             the tap and hands this user the grant (an attached tap is only re-granted), or \
             run `on` through sudo"
        ),
        std::io::ErrorKind::NotFound => format!(
            "{error} — the kernel's uinput module is not loaded: sudo modprobe uinput (or \
             the kernel lacks CONFIG_UINPUT)"
        ),
        _ => error.to_string(),
    }
}

/// The files the retired udev/systemd design left on a machine
/// (night-latenight-1): a rule that tagged the node for logind, a
/// boot oneshot, and the login hand-over pair. Dead weight now —
/// `sudo zenictra attach` arms the grant itself.
pub(crate) const RETIRED: [&str; 5] = [
    "/etc/udev/rules.d/60-zenictra-uinput.rules",
    "/usr/lib/udev/rules.d/60-zenictra-uinput.rules",
    "/etc/systemd/system/zenictra-attach.service",
    "/etc/systemd/system/zenictra-handover.path",
    "/etc/systemd/system/zenictra-handover.service",
];

/// Which of the retired files this machine still carries.
pub(crate) fn retired_plumbing() -> Vec<&'static str> {
    RETIRED
        .iter()
        .copied()
        .filter(|path| Path::new(path).exists())
        .collect()
}

/// True when systemd is PID 1 here (the canonical test: the runtime
/// directory only exists under systemd).
pub(crate) fn systemd_is_pid1() -> bool {
    Path::new("/run/systemd/system").exists()
}

/// The removal recipe for the retired files `found` — pure, so the
/// doctor's wording is pinned by tests. `systemd` says whether the
/// unit step applies (a non-systemd host only needs the removals).
pub(crate) fn retired_remedy(found: &[&str], systemd: bool) -> String {
    let units = found
        .iter()
        .any(|p| p.ends_with(".path") || p.ends_with(".service"));
    let mut steps: Vec<String> = Vec::new();
    if systemd && units {
        steps.push(
            "sudo systemctl disable --now zenictra-handover.path zenictra-attach.service"
                .to_string(),
        );
    }
    steps.push(format!("sudo rm -f {}", found.join(" ")));
    if found.iter().any(|p| p.contains("udev")) {
        steps.push("sudo udevadm control --reload-rules".to_string());
    }
    format!(
        "the retired udev/systemd plumbing is still installed ({}) — dead weight now, `sudo \
         zenictra attach` arms the grant itself; remove it: {}",
        found.join(", "),
        steps.join(" && ")
    )
}

#[cfg(test)]
#[path = "../../test/inject/grant_node_tests.rs"]
mod tests;
