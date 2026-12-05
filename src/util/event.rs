/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use crate::anymap::AnyMap;
use std::{
    any::Any,
    collections::HashMap,
    sync::{LazyLock, Mutex, MutexGuard},
};

#[derive(Debug)]
pub struct Event {
    id: String,
    pub data: AnyMap,
}
#[derive(Default)]
pub struct EventBus {
    listeners: Vec<Listener>,
}
pub type Listener = fn(&mut Event);
pub struct EventBusMap {
    buses: HashMap<String, EventBus>,
}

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
    pub fn set<T: Any>(&mut self, key: impl Into<String>, value: T) -> &mut Self {
        self.data.set(key, value);
        self
    }
    pub fn is_cancelled(&self) -> bool {
        if let Some(cancelled) = self.data.get::<bool>("cancel") {
            return *cancelled;
        }
        false
    }
    pub fn cancel(&mut self) {
        self.data.set("cancel", true);
    }
}

pub static BUS: LazyLock<Mutex<EventBusMap>> = LazyLock::new(|| Mutex::new(EventBusMap::new()));

pub fn bus() -> MutexGuard<'static, EventBusMap> {
    BUS.lock().unwrap()
}

impl EventBusMap {
    pub fn new() -> EventBusMap {
        EventBusMap {
            buses: HashMap::new(),
        }
    }
    pub fn call(&self, event: &mut Event) {
        if let Some(bus) = self.buses.get(&event.id) {
            bus.call(event);
        }
    }
    pub fn listen(&mut self, id: impl Into<String>, listener: Listener) {
        self.buses.entry(id.into()).or_default().listen(listener);
    }
    pub fn unlisten(&mut self, id: impl AsRef<String>) {
        if let Some(bus) = self.buses.get_mut(id.as_ref()) {
            bus.unlisten();
            if bus.size() <= 0 {
                self.buses.remove(id.as_ref());
            }
        }
    }
    pub fn size(&self) -> usize {
        self.buses.len()
    }

    pub fn clear(&mut self, id: impl AsRef<String>) {
        self.buses.remove(id.as_ref());
    }

    pub fn clear_all(&mut self) {
        self.buses.clear();
    }
}
impl EventBus {
    pub fn new() -> EventBus {
        EventBus {
            listeners: Vec::new(),
        }
    }
    pub fn call(&self, event: &mut Event) {
        for listener in self.listeners.iter() {
            listener(event);
            if event.is_cancelled() {
                break;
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
