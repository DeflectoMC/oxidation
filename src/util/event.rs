/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use crate::anymap::AnyMap;

pub struct Event {
    pub data: AnyMap,
    id: String
}
pub struct EventBus {
    listeners: Vec<Listener>,
}
pub type Listener = fn(&mut Event);
pub struct EventBusMap {}


impl Event {
    pub fn new(id: impl Into<String>) -> Event {
        Event {
            data: AnyMap::new(),
            id: id.into(),
        }
    }
    pub fn event_id(&self) -> &String {
        &self.id
    }
    pub fn is_cancelled(&self) -> bool {
        if let Some(cancelled) = self.data.get::<bool>("cancel") {
            return *cancelled
        }
        false
    }
    pub fn cancel(&mut self) {
        self.data.set("cancel", true);
    }
}
impl EventBusMap {} //todo
impl EventBus {
    pub fn new() -> EventBus {
        EventBus {
            listeners: Vec::new(),
        }
    }
    pub fn call(&mut self, event: &mut Event) {
        for listener in self.listeners.iter() {
            listener(event);
            if event.is_cancelled() {
                break
            }
        }
    }
    pub fn listen(&mut self, listener: Listener) {
        self.listeners.push(listener);
    }
    pub fn unlisten(&mut self) -> &mut Self {
        self.listeners.pop();
        self
    }
    pub fn clear(&mut self) -> &mut Self {
        self.listeners.clear();
        self
    }
    pub fn size(&self) -> usize {
        self.listeners.len()
    }
}
