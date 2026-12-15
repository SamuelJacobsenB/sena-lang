#[derive(Debug, Clone)]
pub struct Source {
    name: String,
    content: String,
    line_starts: Vec<usize>,
}

impl Source {
    pub fn new(name: impl Into<String>, content: impl Into<String>) -> Self {
        let content = content.into();

        let mut line_starts = vec![0];

        for (index, byte) in content.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }

        Self {
            name: name.into(),
            content,
            line_starts,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn line_index(&self, offset: usize) -> usize {
        let offset = offset.min(self.content.len());

        self.line_starts
            .partition_point(|&start| start <= offset)
            .saturating_sub(1)
    }

    pub fn line_column(&self, offset: usize) -> (usize, usize) {
        let offset = self.floor_char_boundary(offset.min(self.content.len()));
        let line = self.line_index(offset);

        let line_start = self.line_starts[line];

        let column = self.content[line_start..offset].chars().count();

        (line + 1, column + 1)
    }

    pub fn line_text(&self, line: usize) -> Option<&str> {
        let (start, end) = self.line_range(line)?;
        self.content.get(start..end)
    }

    pub fn line_range(&self, line: usize) -> Option<(usize, usize)> {
        let start = *self.line_starts.get(line)?;

        let mut end = self
            .line_starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.content.len());

        if end > start && self.content.as_bytes()[end - 1] == b'\n' {
            end -= 1;
        }

        if end > start && self.content.as_bytes()[end - 1] == b'\r' {
            end -= 1;
        }

        Some((start, end))
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    fn floor_char_boundary(&self, mut offset: usize) -> usize {
        while !self.content.is_char_boundary(offset) {
            offset -= 1;
        }

        offset
    }
}
