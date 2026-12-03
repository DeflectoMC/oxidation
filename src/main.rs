/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use oxidation::event::{Event, Listener, bus};
use oxidation::jokes;
use std::env;
use oxidation::event::{bus, Event, Listener};
use oxidation::input_parser;

fn main() {
    println!("hello world from Oxidation Text Editor");
    let args: Vec<String> = env::args().collect();
    if args.contains(&String::from("--marquaad")) {
        jokes::summon_marquaad();
    }
    let l: Listener = |event| {
        event.cancel();
        println!("listener: event: {:#?}", event);
    };
    bus().listen("test", l);
    bus().call(&mut Event::new("test").set("test", "hi"));

    // Expected output from simulating the parser
    //
    // up arrow
    // down arrow
    // A
    // B
    input_parser::simulate_parsing();
}
