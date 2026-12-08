/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use oxidation::event::{Event, Listener, bus};
use oxidation::{GapBuffer, jokes};
use std::env;
use std::os::fd::AsRawFd;

use crate::input::Key;

mod input;
mod terminal;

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

    // GapBuffer example
    let mut buf = GapBuffer::with_capacity(15);
    for i in 0..10 {
        buf.insert(i as usize, char::from_digit(i, 10).expect("digit"));
    }
    buf.print(); // 0123456789
    buf.insert(5, 'A');
    buf.print(); // 01234A56789
    buf.insert(7, 'B');
    buf.print(); // 01234A5B6789

    // force resize by going outside boundaries
    for i in 0..10 {
        buf.insert(i as usize, char::from_digit(i, 10).expect("digit"));
    }
    buf.print(); // 012345678901234A5B6789

    let stdin = std::io::stdin();

    println!("entering raw mode: press ctrl-c to exit");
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
