//! In-window menu for Windows, Linux and selections with multiple carets.
use crate::editor::Editor;
use crate::window::Command;

const ITEMS: [(&str, Command); 6] = [
    ("Undo", Command::Undo),
    ("Redo", Command::Redo),
    ("Cut", Command::Cut),
    ("Copy", Command::Copy),
    ("Paste", Command::Paste),
    ("Select All", Command::SelectAll),
];

pub struct Popup {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub row: f32,
    pub selected: Option<usize>,
    enabled: [bool; ITEMS.len()],
}

impl Popup {
    pub fn new(at: (f32, f32), size: (f32, f32), row: f32, editor: &Editor) -> Self {
        let width = (row * 6.5).min(size.0);
        let row = row.min(size.1 / ITEMS.len() as f32);
        let editable = !editor.doc.read_only;
        let selected = editor.sels().iter().any(|s| !s.is_empty());
        Self {
            x: at.0.min(size.0 - width).max(0.),
            y: at.1.min(size.1 - row * ITEMS.len() as f32).max(0.),
            width,
            row,
            selected: None,
            enabled: [
                editable && editor.doc.can_undo(),
                editable && editor.doc.can_redo(),
                editable && selected,
                selected,
                editable,
                editor.len() > 0,
            ],
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = (&'static str, bool)> + '_ {
        ITEMS.iter().map(|item| item.0).zip(self.enabled)
    }

    pub fn hit(&self, (x, y): (f32, f32)) -> Option<usize> {
        if x < self.x || x >= self.x + self.width || y < self.y || self.row <= 0. {
            return None;
        }
        let index = ((y - self.y) / self.row) as usize;
        self.enabled.get(index).copied().unwrap_or(false).then_some(index)
    }

    pub fn step(&mut self, backwards: bool) {
        let n = ITEMS.len();
        let mut i = self.selected.unwrap_or(if backwards { 0 } else { n - 1 });
        for _ in 0..n {
            i = if backwards { (i + n - 1) % n } else { (i + 1) % n };
            if self.enabled[i] {
                self.selected = Some(i);
                return;
            }
        }
    }

    pub fn command(&self) -> Option<Command> {
        self.selected.map(|i| ITEMS[i].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{document::Document, editor::Indent};

    #[test]
    fn clamps_to_edges_and_skips_disabled_items() {
        let mut ed = Editor::new(Document::empty(None), Indent::Tabs, false);
        let popup = |ed: &Editor| Popup::new((398., 296.), (400., 300.), 30., ed);
        let mut menu = popup(&ed);
        assert_eq!(menu.x + menu.width, 400.);
        assert_eq!(menu.y + menu.row * 6., 300.);
        assert_eq!(menu.hit((399., 300.)), None);
        assert_eq!(menu.hit((399., 181.)), None);
        menu.step(false);
        assert_eq!(menu.command(), Some(Command::Paste));
        ed.paste("abc");
        ed.select_all();
        let mut menu = popup(&ed);
        menu.step(false);
        assert_eq!(menu.command(), Some(Command::Undo));
        menu.step(false);
        assert_eq!(menu.command(), Some(Command::Cut));
        ed.doc.read_only = true;
        let mut menu = popup(&ed);
        menu.step(true);
        assert_eq!(menu.command(), Some(Command::SelectAll));
        menu.step(true);
        assert_eq!(menu.command(), Some(Command::Copy));
        assert_eq!(menu.hit((399., 241.)), None);
    }
}
