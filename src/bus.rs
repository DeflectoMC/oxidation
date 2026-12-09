use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex, MutexGuard},
};

use crate::Command::{InsertChar, MoveCursor, Render};

type Handler = Box<dyn FnMut(&Command) + Send>;

pub static BUS_V2: LazyLock<Mutex<Bus>> = LazyLock::new(|| Mutex::new(Bus::default()));

pub fn bus_v2() -> MutexGuard<'static, Bus> {
    BUS_V2.lock().unwrap()
}

#[derive(Default)]
pub struct Bus {
    next: u64,
    handlers: HashMap<CommandKind, HashMap<u64, Handler>>,
}

impl Bus {
    // Stateless handlers
    pub fn subscribe(&mut self, kind: CommandKind, handler: Handler) -> u64 {
        self.handlers
            .entry(kind)
            .or_default()
            .insert(self.next, handler);
        self.next += 1;
        self.next
    }

    // Stateful handlers
    pub fn subscribe_method<S: 'static + Send>(
        &mut self,
        kind: CommandKind,
        // Rc is a reference counted object. Rc::clone increments the counter,
        // and is decremented when dropped. The original object is dropped when
        // the counter reaches 0.
        //
        // RefCell allows multiple owners the ability to request a mutable reference
        // with borrow_mut(). A panic! occurs when an owner requests to borrow
        // while another owner already holds the mutable reference.
        obj: Arc<Mutex<S>>,
        handler: fn(&mut S, &Command),
    ) -> u64 {
        let obj = obj.clone();
        let box_handler: Handler =
            Box::new(move |c: &Command| handler(&mut obj.lock().unwrap(), c));
        self.subscribe(kind, box_handler)
    }

    pub fn emit(&mut self, command: &Command) {
        if let Some(handlers) = self.handlers.get_mut(&command.kind()) {
            for handler in handlers.values_mut() {
                handler(command);
            }
        }
    }
}

pub enum Command {
    InsertChar(char),
    MoveCursor(i32, i32),
    Render(),
}

impl Command {
    pub fn kind(&self) -> CommandKind {
        match self {
            InsertChar(_) => CommandKind::InsertChar,
            MoveCursor(_, _) => CommandKind::MoveCursor,
            Render() => CommandKind::Render,
        }
    }
}

#[derive(Eq, Hash, PartialEq)]
pub enum CommandKind {
    InsertChar,
    MoveCursor,
    Render,
}
