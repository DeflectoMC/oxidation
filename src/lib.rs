/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

#[path = "util/anymap.rs"]
pub mod anymap;

#[path = "util/event.rs"]
pub mod event;

#[path = "util/jokes.rs"]
pub mod jokes;

#[path = "fileio/fileio.rs"]
pub mod fileio;

pub mod input;
pub mod terminal;
pub mod gap_buffer;

pub use gap_buffer::GapBuffer;
