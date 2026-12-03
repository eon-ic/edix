use std::{cell::RefCell, io::stdout, path::Path};

pub type AppResult<T> = std::result::Result<T, Error>;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use parking_lot::RwLock;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    text::Line,
    widgets::{Paragraph, Wrap},
};

use crate::{
    buffers::Buffers,
    command::{
        Command::{self, Cursor, SwitchMode},
        CommandBus, CursorCommand,
    },
    error::Error,
    utils::Mode,
};

pub struct App {
    command_bus: CommandBus,
    buffers: RwLock<Buffers>,
    input_mode: Mode, // 缓存当前激活的 Buffer（使用 RefCell 方便内部可变性）
    // 脏标记：标记是否需要重新生成 Lines
    is_dirty: bool,
    // 缓存上次生成的 Lines，避免重复分配内存
    cached_lines: RefCell<Vec<Line<'static>>>,
    scroll_offset: usize,
}

impl App {
    pub fn new() -> AppResult<Self> {
        let mut buffers = Buffers::new();
        buffers.create_buffer(&Path::new("/home/eon/notes/123"))?;

        Ok(Self {
            command_bus: CommandBus::default(),
            input_mode: Mode::Normal,
            is_dirty: true,
            buffers: RwLock::new(buffers),
            cached_lines: RefCell::new(vec![]),
            scroll_offset: 0,
        })
    }

    pub fn run(&mut self) -> AppResult<()> {
        let mut terminal = ratatui::init();
        crossterm::execute!(stdout(), crossterm::cursor::SetCursorStyle::BlinkingBlock,)?;
        ratatui::crossterm::terminal::enable_raw_mode()?;

        let result = self.run_inner(&mut terminal);
        ratatui::crossterm::terminal::disable_raw_mode()?;
        ratatui::restore();
        result
    }

    fn run_inner(&mut self, terminal: &mut DefaultTerminal) -> AppResult<()> {
        loop {
            terminal.draw(|frame| {
                let _ = self.render(frame);
            })?;
            match event::read()? {
                Event::Key(key) => self.handle_key(key)?,
                _ => {}
            }
            if let Some(command) = self.command_bus.read() {
                match command {
                    Command::Quit => {
                        break Ok(());
                    }
                    Command::SwitchMode(mode) => self.input_mode = mode,
                    Command::Insert(s) => self.buffers.write().mut_buffer()?.insert(&s),
                    Command::Enter => self.buffers.write().mut_buffer()?.enter(),
                    Command::Delete(r) => self.buffers.write().mut_buffer()?.delete(r),
                    Command::Cursor(cursor_command) => match cursor_command {
                        CursorCommand::MoveRight => self.buffers.write().mut_buffer()?.move_right(),
                        CursorCommand::MoveLeft => self.buffers.write().mut_buffer()?.move_left(),
                        CursorCommand::MoveDown => self.buffers.write().mut_buffer()?.move_down(),
                        CursorCommand::MoveUp => self.buffers.write().mut_buffer()?.move_up(),
                    },
                }
                self.mark_dirty();
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> AppResult<()> {
        if key.is_release() {
            return Ok(());
        }
        if key.code.is_esc() && self.input_mode != Mode::Normal {
            self.command_bus.write(SwitchMode(Mode::Normal))?;
        }
        match key.code {
            KeyCode::Char(c) => match self.input_mode {
                Mode::Insert => self
                    .command_bus
                    .write(Command::Insert(c.to_string().into())),
                Mode::Normal => match c {
                    'q' => self.command_bus.write(Command::Quit),
                    ':' => self.command_bus.write(SwitchMode(Mode::Command)),
                    'a' => self.command_bus.write(SwitchMode(Mode::Insert)),
                    'v' => self.command_bus.write(SwitchMode(Mode::Visual)),
                    'h' => self.command_bus.write(Cursor(CursorCommand::MoveLeft)),
                    'l' => self.command_bus.write(Cursor(CursorCommand::MoveRight)),
                    'j' => self.command_bus.write(Cursor(CursorCommand::MoveDown)),
                    'k' => self.command_bus.write(Cursor(CursorCommand::MoveUp)),
                    _ => Ok(()),
                },
                _ => Ok(()),
            },
            KeyCode::Backspace => self.command_bus.write(Command::Delete((0..1).into())),
            KeyCode::Enter => self.command_bus.write(Command::Enter),
            _ => Ok(()),
        }?;
        Ok(())
    }
    // 2. 当文本或光标变化时，调用此方法标记为脏
    pub fn mark_dirty(&mut self) {
        self.is_dirty = true;
    }
    fn render(&mut self, frame: &mut Frame) -> AppResult<()> {
        let area = frame.area();

        // 3. 划分布局
        let layout = Layout::new(Direction::Horizontal, [Constraint::Fill(1)]).split(area);

        let editor_area = layout[0];
        let viewport_height = editor_area.height as usize;

        // 4. 核心优化：只在脏标记为 true 时重新生成 Lines
        if self.is_dirty {
            let buffers_guard = self.buffers.read(); // 假设用的是 std::sync::RwLock
            let buffer = buffers_guard.buffer()?;
            let new_lines = buffer.visible_lines(self.scroll_offset, viewport_height)?;

            frame.set_cursor_position(buffer.cursor()?);
            // 更新缓存
            *self.cached_lines.borrow_mut() = new_lines;
            // 重置脏标记
            self.is_dirty = false;
        }

        // 5. 从缓存中取出 Lines 进行渲染
        // 注意：这里需要克隆或借用，为了简单起见，我们直接借用并渲染
        let lines = self.cached_lines.borrow();

        let paragraph = Paragraph::new(lines.as_slice()).wrap(Wrap { trim: true });
        frame.render_widget(paragraph, editor_area);

        Ok(())
    }
}
