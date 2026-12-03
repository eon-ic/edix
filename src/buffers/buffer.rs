use std::{
    ffi::OsStr,
    fs::File,
    path::{Path, PathBuf},
    range::Range,
    sync::Arc,
};

use parking_lot::RwLock;
use ratatui::{
    layout::Position,
    text::{Line, Span},
};
use ropey::Rope;
use string_width::string_width;

use crate::{
    app::AppResult,
    buffers::cursor::Cursor,
    error::Error,
    utils::{calculate_line_width, expand_tabs},
};
#[derive(Debug)]
pub struct BufferCore {
    pub context: Rope,
    pub cursor: Cursor,
}
#[derive(Debug)]
pub struct BufferCache {
    pub line_char: usize,
    pub line_width: usize,
}
#[allow(unused)]
#[derive(Debug)]
pub struct Buffer {
    file: Arc<PathBuf>,
    name: Arc<str>,
    id: u16,
    core: RwLock<BufferCore>,
    cache: RwLock<BufferCache>,
}
pub const TAB_WIDTH: usize = 4; // 你的全局 Tab 宽度配置
impl Buffer {
    pub fn new(id: u16, file: &Path) -> AppResult<Self> {
        let context = Rope::from_reader(File::open(file)?)?;
        let cursor = Cursor::default();
        let buffer = Self {
            file: Arc::new(file.to_path_buf()),
            id,
            name: file
                .file_name()
                .unwrap_or(OsStr::new("Unknow"))
                .to_string_lossy()
                .into(),
            core: RwLock::new(BufferCore { context, cursor }),
            cache: RwLock::new(BufferCache {
                line_char: 0,
                line_width: 0,
            }),
        };
        buffer.refresh_cache();
        Ok(buffer)
    }
    pub fn delete(&self, range: Range<i32>) {
        let (delete_range, delete_width) = {
            let core = self.core.read();

            if core.context.len_bytes() == 0 {
                return;
            }

            let cache = self.cache.read();
            let pos = cache.line_char;
            let start = (pos as i32 + range.start) as usize;
            let end = (pos as i32 + range.end) as usize;
            let range = start..end;
            let slice = core.context.slice(range.clone());
            (range, string_width(&slice.to_string()))
        };
        {
            let mut core = self.core.write();
            core.context.remove(delete_range);
            if core.cursor.col > 0 {
                core.cursor.col -= delete_width;
            }
        }
        self.refresh_cache();
    }
    pub fn insert(&self, key: &str) {
        {
            let mut core = self.core.write();
            let cache = self.cache.read();

            core.context.insert(cache.line_char, key);
            core.cursor.col += string_width(key);
        }
        self.refresh_cache();
    }
    pub fn visible_lines(
        &self,
        scroll_offset: usize,
        viewport_height: usize,
    ) -> AppResult<Vec<Line<'static>>> {
        // 1. 缩小锁的作用域：只提取必要的字符串数据，立即释放锁
        let lines_data: Vec<String> = {
            let core = self.core.read(); // 假设使用的是 parking_lot，无需 unwrap

            // 检查范围（可选，取决于你是否需要严格报错）
            let total_lines = core.context.len_lines();
            if scroll_offset >= total_lines {
                return Err(Error::BufferIndexOutOfRange {
                    index: scroll_offset,
                    len: total_lines,
                });
            }

            core.context
                .lines()
                .skip(scroll_offset)
                .take(viewport_height)
                .map(|l| expand_tabs(&l.to_string(), TAB_WIDTH)) // 直接转为 String
                .collect()
        }; // 锁在这里已经自动释放（Drop）

        // 2. 在锁外部进行耗时的 UI 结构体构建
        Ok(lines_data
            .into_iter()
            .map(|s| Line::from(Span::raw(s))) // String 实现了 Into<Cow<'static, str>>
            .collect())
    }
    pub fn cursor(&self) -> AppResult<Position> {
        let core = self.core.read();
        Ok(Position {
            x: core.cursor.col as u16,
            y: core.cursor.row as u16,
        })
    }

    pub fn move_right(&self) {
        let mut core = self.core.write();
        let mut cache = self.cache.write();
        if cache.line_char >= core.context.len_chars() - 1 {
            return;
        }

        let c = core.context.char(cache.line_char);
        let width = string_width(&c.to_string());
        if cache.line_width <= core.cursor.col {
            // 跨行：直接更新 cursor
            core.cursor.row += 1;
            core.cursor.col = 0;

            // 直接增量更新 cache，避免调用 refresh_cache 带来的重复计算和锁竞争
            // 新行的起始 char 偏移量 = 当前 char 偏移量 + 1（因为跳过了一个 '\n'）
            cache.line_char += 1;
            // 注意：line_width 需要重新计算，因为新行的宽度未知
            // 这里可以只计算新行的宽度，而不需要重新计算 line_char
            let line_str = core.context.line(core.cursor.row).to_string();
            let line_width = calculate_line_width(&line_str, TAB_WIDTH);
            cache.line_width = line_width;
        } else {
            // 同行：正常移动
            core.cursor.col += width;
            cache.line_char += 1;
        }
    }
    pub fn move_left(&self) {
        let mut core = self.core.write();
        let mut cache = self.cache.write();

        let c = core.context.char(cache.line_char);
        let width = string_width(&c.to_string());
        if core.cursor.col <= 0 {
            if core.cursor.row > 0 {
                // 跨行：直接更新 cursor
                core.cursor.row -= 1;
                let line_str = core.context.line(core.cursor.row).to_string();

                let line_width = calculate_line_width(&line_str, TAB_WIDTH);
                core.cursor.col = line_width.saturating_sub(1);

                // 直接增量更新 cache，避免调用 refresh_cache 带来的重复计算和锁竞争
                // 新行的起始 char 偏移量 = 当前 char 偏移量 + 1（因为跳过了一个 '\n'）
                cache.line_char -= 1;
                // 注意：line_width 需要重新计算，因为新行的宽度未知
                // 这里可以只计算新行的宽度，而不需要重新计算 line_char
                cache.line_width = line_width;
            }
        } else {
            // 同行：正常移动
            core.cursor.col -= width;
            cache.line_char -= 1;
        }
    }
    pub fn move_down(&self) {
        let is_refresh = {
            let mut core = self.core.write();
            if core.cursor.row < core.context.len_lines().saturating_sub(1) {
                core.cursor.row += 1;
                true
            } else {
                false
            }
        };
        if is_refresh {
            self.refresh_cache();
            let mut core = self.core.write();
            let cache = self.cache.read();
            if core.cursor.col > cache.line_width {
                core.cursor.col = cache.line_width.saturating_sub(1)
            }
        }
    }
    pub fn move_up(&self) {
        let is_refresh = {
            let mut core = self.core.write();
            if core.cursor.row > 0 {
                core.cursor.row -= 1;
                true
            } else {
                false
            }
        };
        if is_refresh {
            self.refresh_cache();
            let mut core = self.core.write();
            let cache = self.cache.read();
            if core.cursor.col > cache.line_width {
                core.cursor.col = cache.line_width.saturating_sub(1)
            }
        }
    }
    pub fn enter(&self) {
        {
            let mut core = self.core.write();
            let cache = self.cache.read();
            core.context.insert(cache.line_char, "\n");
            core.cursor.row += 1;
            core.cursor.col = 0;
        }
        self.refresh_cache();
    }
    pub fn refresh_cache(&self) {
        let mut cache = self.cache.write();
        let core = self.core.read();

        let line_char = core.context.line_to_char(core.cursor.row) + core.cursor.col;
        cache.line_char = line_char;

        let line_str = core.context.line(core.cursor.row).to_string();
        cache.line_width = calculate_line_width(&line_str, TAB_WIDTH)
    }
}
