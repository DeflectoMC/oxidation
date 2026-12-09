use std::io::{Write, stdout};

use crate::{Command};

pub struct Cursor {
    x: i32,
    y: i32,
}

impl Default for Cursor {
    fn default() -> Self {
        // terminal top/left starts at 1,1
        Self { x: 1, y: 1 }
    }
}

impl Cursor {
    pub fn on_change(&mut self, c: &Command) {
        match c {
            Command::MoveCursor(x, y) => {
                self.x = std::cmp::max(1, self.x + x);
                self.y = std::cmp::max(1, self.y + y);
            },
            _ => println!("unexpected event"),
        }

        // TODO: move to renderer. there is currently a deadlock
        // if you try to emit within handler. One idea I have
        // is to pass the bus as an argument into the handlers
        print!("\x1b[{};{}H", self.x, self.y);
        stdout().flush().unwrap();

    }

    pub fn get_coords(&self) -> (i32, i32) {
        (self.x, self.y)
    }
}
