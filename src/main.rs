/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use std::env;
use oxidation::jokes;
use oxidation::event::{Event, EventBus, Listener};

fn main() {
    println!("hello world from Oxidation Text Editor");
    let args: Vec<String> = env::args().collect();
    if args.contains(&String::from("--marquaad")) {
        jokes::summon_marquaad();
    }
    let l: Listener = |event| {
        event.cancel();
        println!("listener: event id: {}", event.event_id());
    };
    let mut bus = EventBus::new();
    bus.listen(l);
    bus.call(&mut Event::new("test"));
}
