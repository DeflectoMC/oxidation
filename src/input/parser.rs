/**
* This is currently a work in progress. See todos for work remaining.
*
* TODO: Remaining work I can think of right now...
* 1. Create InputParser, #parse_input(b: u8) -> Option<Key>
* 2. Create InputStream, Impl Iterator Item<Key>
* 3. Implement termios RawMode RAII guard
* 4. Implement read
* 5. Migt need poll or epoll for timed reads. Consider mio for os compatibility
*/ 
pub struct Parser { state: State }

impl Parser {
    pub fn new() -> Self {
        Self { state: State::Ground }
    }

    pub fn parse(&mut self, b: Option<u8>) -> Option<Key> {
        let (next_state, maybe_key) = step(self.state, b);
        self.state = next_state;
        maybe_key
    }

}

// compiler warnings about new without default,
// sounds like we need default behavior when constructor doesn't require args
impl Default for Parser {
    fn default() -> Self {
        Parser::new()
    }
}

/**
* This state machine transitions was inspired by Paul Williams's
* DEC/ANSI compatible parser https://vt100.net/emu/dec_ansi_parser
*/
fn step(s: State, b: Option<u8>) -> (State, Option<Key>) {
    match (s, b) {
        (State::Ground, Some(ESC)) => (State::Escape, None),
        (State::Ground, Some(0x03)) => (State::Ground, Some(Key::CtrlC)),
        (State::Ground, Some(c)) => (State::Ground, Some(Key::Char(c as char))),
        (State::Escape, Some(OPEN_BRACKET)) => (State::Csi, None),
        // this is when escape key is pressed and not part of some sequence like up arrow
        (State::Escape, None) => (State::Ground, Some(Key::Esc)),
        (State::Csi, Some(0x41)) => (State::Ground, Some(Key::UpArrow)),
        (State::Csi, Some(0x42)) => (State::Ground, Some(Key::DownArrow)),
        (State::Csi, Some(0x43)) => (State::Ground, Some(Key::RightArrow)),
        (State::Csi, Some(0x44)) => (State::Ground, Some(Key::LeftArrow)),
        (s, _) => (s, None), // bad input - discard byte and remain in state
    }
}

pub enum Key {
    Char(char),
    UpArrow,
    DownArrow,
    LeftArrow,
    RightArrow,
    CtrlC,
    Esc,
}

const ESC: u8 = 0x1b;
const OPEN_BRACKET: u8 = 0x5b;

#[derive(PartialEq, Clone, Copy)]
enum State {
    Ground,
    Escape,
    Csi,
    Exit,
}


/**
* This is a temporary function for testing the parser's state machine
* transitions. It uses hardcoded inputs so the output is always deterministic.
*
* Expected print statements:
* 1. up arrow
* 2. down arrow
* 3. A
* 4. B
*
* The state machine works by looking at the current state and input byte
* and makes a decision on the appropriate next state. See #step for
* more details. When enough information is for a full keypress is
* determined, step optionally returns a Key enum.
*/
pub fn simulate_parsing() {
    let inputs = [
        0x1B, 0x5B, 0x41, // up arrow
        0x1B, 0x5B, 0x42, // down arrow
        0x41, // A
        0x42, // B
        0x03, // ctrl-c => should exit
        0x43, // C is unreachabel
    ];

    let mut state = State::Ground;
    let mut i = 0;

    while state != State::Exit {
        let b: u8 = inputs[i];

        let (next_state, key) = step(state, Some(b));

        state = next_state;
        i += 1;

        match key {
            Some(Key::CtrlC) => { state = State::Exit },
            Some(Key::UpArrow) => println!("up arrow"),
            Some(Key::DownArrow) => println!("down arrow"),
            Some(Key::RightArrow) => println!("right arrow"),
            Some(Key::LeftArrow) => println!("left arrow"),
            Some(Key::Char(c)) => println!("{}", c),
            Some(Key::Esc) => println!("escape"),
            None => continue,
        }
    }
}
