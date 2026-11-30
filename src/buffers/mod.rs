use std::{collections::HashMap, path::Path};

use crate::{app::AppResult, error::Error};
mod buffer;
mod cursor;
pub use buffer::Buffer;
use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};
pub struct Buffers {
    buffers: HashMap<u16, RwLock<Buffer>>,
    pub current: u16,
}

impl Buffers {
    pub fn new() -> Self {
        Self {
            buffers: HashMap::new(),
            current: 0,
        }
    }
    pub fn create_buffer(&mut self, file: &Path) -> AppResult<u16> {
        let id = match self.buffers.keys().last() {
            Some(i) => i + 1,
            None => 0,
        };
        self.current = id;
        let buffer = RwLock::new(Buffer::new(id, file)?);
        self.buffers.insert(id, buffer);
        Ok(id)
    }
    #[allow(unused)]
    pub fn find_buffer(&self, id: u16) -> AppResult<&RwLock<Buffer>> {
        self.buffers.get(&id).ok_or(Error::NoBuffer)
    }
    pub fn buffer(&self) -> AppResult<RwLockReadGuard<'_, Buffer>> {
        self.buffers
            .get(&self.current)
            .ok_or(Error::NoBuffer)
            .and_then(|b| Ok(b.read()))
    }
    pub fn mut_buffer(&mut self) -> AppResult<RwLockWriteGuard<'_, Buffer>> {
        self.buffers
            .get(&self.current)
            .ok_or(Error::NoBuffer)
            .and_then(|b| Ok(b.write()))
    }
}
