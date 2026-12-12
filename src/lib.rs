// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! zenictra userspace library.
//!
//! The M0 loader lands here: the attach/on/off/detach lifecycle
//! over the pinned eBPF objects (see the project contract in
//! README.md). Until then this crate exists to keep the stable
//! 1.98.1 lane of the pipeline honest — the root package builds,
//! formats, and clippies green.
