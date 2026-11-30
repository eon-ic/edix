use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// 当前没有打开任何 Buffer
    NoBuffer,
    /// 索引越界
    BufferIndexOutOfRange { index: usize, len: usize },
    /// 文件 IO 失败
    Io(std::io::Error),
    /// 解析/编码错误
    Parse(String),
}

// 实现 Display，让错误能被人读
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoBuffer => write!(f, "no buffer is currently open"),
            Error::BufferIndexOutOfRange { index, len } => {
                write!(f, "buffer index {index} out of range (len {len})")
            }
            Error::Io(e) => write!(f, "io error: {e}"),
            Error::Parse(msg) => write!(f, "parse error: {msg}"),
        }
    }
}

// 实现 std::error::Error，让 ? 运算符和 Box<dyn Error> 能配合使用
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}
impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}
