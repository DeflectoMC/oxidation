/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use crate::anymap::AnyMap;

pub struct Event {
    pub data: AnyMap,
}
pub struct EventBus {
    listeners: Vec<Listener>,
}
pub type Listener = fn(Event);

impl Event {} //todo
impl EventBus {} //todo
