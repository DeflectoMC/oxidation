/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use std::any::Any;
use std::collections::HashMap;

#[derive(Debug)]
pub struct AnyMap {
    data: HashMap<String, Box<dyn Any>>,
}

impl AnyMap {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn has(&self, key: impl Into<String>) -> bool {
        self.data.contains_key(&key.into())
    }

    pub fn set<T: Any>(&mut self, key: impl Into<String>, value: T) -> &mut Self {
        self.data.insert(key.into(), Box::new(value));
        self
    }

    pub fn get<T: Any>(&self, key: impl AsRef<str>) -> Option<&T> {
        self.data.get(key.as_ref())?.downcast_ref::<T>()
    }

    pub fn mutate<T: Any>(&mut self, key: impl AsRef<str>) -> Option<&mut T> {
        self.data.get_mut(key.as_ref())?.downcast_mut::<T>()
    }

    pub fn or_insert<T: Any>(&mut self, key: impl Into<String>, value: T) -> &mut Self {
        let key = key.into();
        self.data.entry(key).or_insert(Box::new(value));
        self
    }
}
