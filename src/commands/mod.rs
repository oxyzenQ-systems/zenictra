// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The CLI verbs. Every verb prints its own summary and returns a
//! process exit code; `main` stays a thin dispatch.

pub mod attach;
pub mod config_setup;
pub mod detach;
pub mod doctor;
pub mod help;
pub mod off;
pub mod on;
pub mod player;
pub mod setup;
pub mod sig;
pub mod status;
pub mod terminal;
