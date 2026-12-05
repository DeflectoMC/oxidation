/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use oxidation::event::{Event, Listener, bus};
use std::env;
use std::os::fd::AsRawFd;
use oxidation::jokes;
use std::env;
use oxidation::event::{bus, Event, Listener};

use crate::input::Key;

mod terminal;
mod input;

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

    let stdin = std::io::stdin();

    println!("entering cooked mode: press ctrl-c to exit");
    let _cooked_guard = terminal::RawMode::enable(stdin.as_raw_fd()).unwrap();
    let reader = input::Reader::new(stdin);
    let streamer = input::Streamer::new(reader);


    for key in streamer {
        match key {
            Key::Char(c) => println!("{}\r", c),
            Key::Esc => println!("ESC\r"),
            Key::UpArrow => println!("UP\r"),
            Key::DownArrow => println!("DOWN\r"),
            Key::RightArrow => println!("RIGHT\r"),
            Key::LeftArrow => println!("LEFT\r"),
            Key::CtrlC => break,
        }
    }
}
