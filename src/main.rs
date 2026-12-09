/* Project: Oxidation Text Editor
 * Copyright © DeflectoMC and Contributors 2026
 * SPDX-License-Identifier: GPL-3.0-only
 * Source: https://github.com/DeflectoMC/oxidation
 */

use oxidation::event::{Event, Listener, bus};
use oxidation::{Command, CommandKind, Cursor, GapBuffer, Renderer, bus_v2, jokes};
use std::env;
use std::os::fd::AsRawFd;
use std::sync::{Arc, Mutex};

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

    // bus v2 example
    let mut bus_v2 = bus_v2();

    // register cursor method (stateful)
    let c = Cursor::default();
    let c = Arc::new(Mutex::new(c));
    // use id for unsubscription (not implemented yet)
    let _cursor_unsub_id =
    bus_v2.subscribe_method(CommandKind::MoveCursor, c.clone(), Cursor::on_change);

    // register render function (stateful)
    // currently 1 render event emitted in Cursor#on_change
    let r = Renderer::new(c);
    let r = Arc::new(Mutex::new(r));
    let _render_unsub_id = bus_v2.subscribe_method(CommandKind::Render, r, Renderer::render);

    // register input char logger (stateless)
    bus_v2.subscribe(CommandKind::InsertChar, Box::new(|c| match c {
        Command::InsertChar(c) => println!("{}\r", c),
        _ => (),
    }));

    let stdin = std::io::stdin();

    println!("entering raw mode: press ctrl-c to exit");
    let _cooked_guard = terminal::RawMode::enable(stdin.as_raw_fd()).unwrap();
    let reader = input::Reader::new(stdin);
    let streamer = input::Streamer::new(reader);

    for key in streamer {
        match key {
            Key::Esc => println!("ESC\r"),
            Key::Char(c) => bus_v2.emit(&Command::InsertChar(c)),
            Key::UpArrow => bus_v2.emit(&Command::MoveCursor(-1, 0)),
            Key::DownArrow => bus_v2.emit(&Command::MoveCursor(1, 0)),
            Key::RightArrow => bus_v2.emit(&Command::MoveCursor(0, 1)),
            Key::LeftArrow => bus_v2.emit(&Command::MoveCursor(0, -1)),
            Key::CtrlC => break,
        }
    }
}
