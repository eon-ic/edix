#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Mode {
    Normal,
    Visual,
    Insert,
    Command,
}

/// 计算包含 Tab 的真实显示宽度
pub fn calculate_line_width(line: &str, tab_width: usize) -> usize {
    let mut width = 0;
    for c in line.chars() {
        if c == '\t' {
            let next_tab_stop = ((width / tab_width) + 1) * tab_width;
            width += next_tab_stop - width;
        } else {
            width += string_width::string_width(&c.to_string());
        }
    }
    width
}

/// 将包含 Tab 的字符串展开为空格字符串
pub fn expand_tabs(line: &str, tab_width: usize) -> String {
    let mut result = String::with_capacity(line.len() * 2); // 预分配空间
    let mut current_width = 0;

    for c in line.chars() {
        if c == '\t' {
            // 计算下一个制表位的位置
            // 例如：tab_width=4，当前宽度=2，则下一个制表位是 4，需要补 2 个空格
            let next_tab_stop = ((current_width / tab_width) + 1) * tab_width;
            let spaces_to_add = next_tab_stop - current_width;

            result.push_str(&" ".repeat(spaces_to_add));
            current_width += spaces_to_add;
        } else {
            result.push(c);
            // 累加普通字符的显示宽度
            current_width += string_width::string_width(&c.to_string());
        }
    }
    result
}
