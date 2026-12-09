use std::{io::{Write, stdout}, sync::{Arc, Mutex}};

use crate::{Command, Cursor};

pub struct Renderer {
    cursor: Arc<Mutex<Cursor>>,
}

impl Renderer {
    pub fn new(cursor: Arc<Mutex<Cursor>>) -> Self {
        Self { cursor }
    }

    pub fn render(&mut self, command: &Command) {
        println!("inside render");
        match command {
            // TODO: add more objects to render
            Command::Render() => {
                let (row, col) = self.cursor.lock().unwrap().get_coords();
                println!("row: {}, col: {}", row, col);

                // print!("\x1b[{};{}H", row, col);
            },
            _ => println!("render other obj"),
        }
        stdout().flush().unwrap();
    }
}

