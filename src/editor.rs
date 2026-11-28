use unicode_segmentation::UnicodeSegmentation;
use crate::{history::read_history_file};

pub struct Editor {
    pub line: String,
    pub cursor: usize,
    pub history_cursor: usize,
    pub input_line: String,
}
impl Editor {
    pub fn reset(&mut self) {
        self.line = String::new();
        self.input_line = String::new();
        self.cursor = 0;
        self.history_cursor = 0;
    }
    pub fn insert(&mut self, c: char) {
        self.line.insert(self.cursor, c);
        self.cursor += c.len_utf8();

        self.input_line = self.line.clone();
        self.history_cursor = 0;
    }
    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let previous = self.line[..self.cursor]
            .char_indices()
            .last()
            .unwrap()
            .0;
        self.line.drain(previous..self.cursor);
        self.cursor = previous;
    }
    pub fn delete(&mut self) {
        if self.cursor >= self.line.len() {
            return;
        }

        let next = self.cursor
            + self.line[self.cursor..]
                .chars()
                .next()
                .unwrap()
                .len_utf8();

        self.line.drain(self.cursor..next);
    }
    pub fn move_left(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor = self.line[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map(|(index, _)| index)
            .unwrap_or(0);
    }
    pub fn move_right(&mut self) {
        if self.cursor >= self.line.len() {
            return;
        }
        if let Some(grapheme) = self.line[self.cursor..].graphemes(true).next() {
            self.cursor += grapheme.len();
        }
    }
    pub fn move_up(&mut self) {
        let lines = read_history_file();
        if self.history_cursor >= lines.lines().count() {
            return;
        }
        if self.history_cursor == 0 {
            self.input_line = self.line.clone();
            self.cursor = self.line.len();
        }
        if let Some(str) = lines.lines().nth_back(self.history_cursor) {
            self.history_cursor += 1;
            self.line = str.to_string();
            self.cursor = self.line.len();
        }
    }
    pub fn move_down(&mut self) {
        let mut lines = read_history_file();
        if self.history_cursor <= 0 {
            return;
        }
        if self.history_cursor == 1 {
            self.history_cursor -= 1;
            self.line = self.input_line.clone();
            self.cursor = self.line.len();
            return;
        }
        lines += "\n";
        lines += &self.line;
        if let Some(str) = lines.lines().nth_back(self.history_cursor) {
            self.history_cursor -= 1;
            self.line = str.to_owned();
            self.cursor = self.line.len();
        }
    }
}