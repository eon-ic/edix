use std::{
    range::Range,
    sync::{
        Arc,
        mpsc::{Receiver, Sender},
    },
};

use crate::{app::AppResult, utils::Mode};

pub enum Command {
    Quit,
    SwitchMode(Mode),
    Cursor(CursorCommand),
    Insert(Arc<str>),
    Delete(Range<i32>),
    Enter,
}

pub enum CursorCommand {
    MoveRight,
    MoveLeft,
    MoveDown,
    MoveUp,
}

pub struct CommandBus {
    rx: Receiver<Command>,
    tx: Sender<Command>,
}

impl CommandBus {
    pub fn write(&mut self, command: Command) -> AppResult<()> {
        self.tx.send(command).expect("Not send this commmand");
        Ok(())
    }
    pub fn read(&mut self) -> Option<Command> {
        match self.rx.try_recv() {
            Ok(c) => Some(c),
            Err(_) => None,
        }
    }
}

impl Default for CommandBus {
    fn default() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Self { rx, tx }
    }
}
