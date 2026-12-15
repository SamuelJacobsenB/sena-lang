use std::fmt::Write;

use crate::{Diagnostic, Label, Source};

pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, diagnostic: &Diagnostic, source: &Source) -> String {
        let mut output = String::new();

        writeln!(
            output,
            "{}[{}]: {}",
            diagnostic.severity, diagnostic.code, diagnostic.message
        )
        .unwrap();

        for label in &diagnostic.labels {
            self.render_label(&mut output, label, source);
        }

        for note in &diagnostic.notes {
            writeln!(output, "   = note: {note}").unwrap();
        }

        for help in &diagnostic.helps {
            writeln!(output, "   = help: {help}").unwrap();
        }

        output
    }

    fn render_label(&self, output: &mut String, label: &Label, source: &Source) {
        let start = label.span.start.min(source.content().len());
        let end = label.span.end.min(source.content().len());

        let (line, column) = source.line_column(start);

        let Some((line_start, line_end)) = source.line_range(line - 1) else {
            return;
        };

        let Some(line_text) = source.line_text(line - 1) else {
            return;
        };

        let line_number_width = line.to_string().len();

        writeln!(output, "  --> {}:{}:{}", source.name(), line, column).unwrap();

        writeln!(output, "{:>width$} |", "", width = line_number_width).unwrap();

        writeln!(
            output,
            "{:>width$} | {}",
            line,
            line_text,
            width = line_number_width
        )
        .unwrap();

        let relative_start = start.saturating_sub(line_start);

        let relative_end = end.min(line_end).saturating_sub(line_start);

        let prefix = &source.content()[line_start..line_start + relative_start];

        let marked = &source.content()[line_start + relative_start..line_start + relative_end];

        let indentation = display_width(prefix);
        let marker_width = display_width(marked).max(1);

        let marker = if label.primary { '^' } else { '-' };

        write!(
            output,
            "{:>width$} | {}{}",
            "",
            " ".repeat(indentation),
            marker.to_string().repeat(marker_width),
            width = line_number_width
        )
        .unwrap();

        if let Some(message) = &label.message {
            write!(output, " {message}").unwrap();
        }

        writeln!(output).unwrap();
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

fn display_width(text: &str) -> usize {
    let mut width = 0;

    for character in text.chars() {
        if character == '\t' {
            width += 4 - (width % 4);
        } else {
            width += 1;
        }
    }

    width
}
