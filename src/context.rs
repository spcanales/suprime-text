//! Shared popup layout and commands. Tab actions carry the clicked tab's stable ID.
use crate::editor::Editor;
use crate::window::{CloseScope, Command};

pub struct Item {
    pub label: &'static str,
    pub command: Command,
    pub enabled: bool,
    pub separator: bool,
}

impl Item {
    fn new(label: &'static str, command: Command, enabled: bool) -> Self {
        Self { label, command, enabled, separator: false }
    }

    fn after_separator(mut self) -> Self {
        self.separator = true;
        self
    }
}

pub struct Popup {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub row: f32,
    pub selected: Option<usize>,
    pub items: Vec<Item>,
}

impl Popup {
    fn layout(at: (f32, f32), size: (f32, f32), row: f32, width: f32, items: Vec<Item>) -> Self {
        let width = width.min(size.0);
        let row = row.min(size.1 / items.len() as f32);
        Self {
            x: at.0.min(size.0 - width).max(0.),
            y: at.1.min(size.1 - row * items.len() as f32).max(0.),
            width,
            row,
            selected: None,
            items,
        }
    }

    pub fn new(at: (f32, f32), size: (f32, f32), row: f32, editor: &Editor) -> Self {
        let editable = !editor.doc.read_only;
        let selected = editor.sels().iter().any(|s| !s.is_empty());
        let items = vec![
            Item::new("Undo", Command::Undo, editable && editor.doc.can_undo()),
            Item::new("Redo", Command::Redo, editable && editor.doc.can_redo()),
            Item::new("Cut", Command::Cut, editable && selected).after_separator(),
            Item::new("Copy", Command::Copy, selected),
            Item::new("Paste", Command::Paste, editable),
            Item::new("Select All", Command::SelectAll, editor.len() > 0).after_separator(),
        ];
        Self::layout(at, size, row, row * 6.5, items)
    }

    pub fn tabs(
        at: (f32, f32),
        size: (f32, f32),
        row: f32,
        id: u64,
        index: usize,
        count: usize,
        has_path: bool,
    ) -> Self {
        #[cfg(target_os = "macos")]
        let spanish = crate::context_macos::prefers_spanish();
        #[cfg(not(target_os = "macos"))]
        let spanish = false;
        let label = |es, en| if spanish { es } else { en };
        let close = |scope| Command::CloseTabs(id, scope);
        let items = vec![
            Item::new(label("Cerrar pestaña", "Close Tab"), close(CloseScope::This), true),
            Item::new(label("Cerrar las demás", "Close Other Tabs"), close(CloseScope::Others), count > 1),
            Item::new(
                label("Cerrar las de la derecha", "Close Tabs to the Right"),
                close(CloseScope::Right),
                index + 1 < count,
            ),
            Item::new(label("Copiar ruta del archivo", "Copy File Path"), Command::CopyTabPath(id), has_path)
                .after_separator(),
        ];
        Self::layout(at, size, row, row * 8.5, items)
    }

    pub fn hit(&self, (x, y): (f32, f32)) -> Option<usize> {
        if x < self.x || x >= self.x + self.width || y < self.y || self.row <= 0. {
            return None;
        }
        let index = ((y - self.y) / self.row) as usize;
        self.items.get(index).is_some_and(|item| item.enabled).then_some(index)
    }

    pub fn step(&mut self, backwards: bool) {
        let n = self.items.len();
        let mut i = self.selected.unwrap_or(if backwards { 0 } else { n - 1 });
        for _ in 0..n {
            i = if backwards { (i + n - 1) % n } else { (i + 1) % n };
            if self.items[i].enabled {
                self.selected = Some(i);
                return;
            }
        }
    }

    pub fn command(&self) -> Option<Command> {
        self.selected.and_then(|i| self.items.get(i)).filter(|item| item.enabled).map(|item| item.command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{document::Document, editor::Indent};

    #[test]
    fn tab_menu_targets_the_clicked_id_and_skips_unavailable_actions() {
        let menu = |index, count, path| Popup::tabs((300., 20.), (400., 300.), 30., 47, index, count, path);
        let mut single = menu(0, 1, false);
        assert_eq!(single.x + single.width, 400.);
        for y in [65., 95., 125.] {
            assert_eq!(single.hit((350., y)), None);
        }
        single.step(true);
        assert_eq!(single.command(), Some(Command::CloseTabs(47, CloseScope::This)));
        let mut last = menu(2, 3, true);
        last.step(true);
        assert_eq!(last.command(), Some(Command::CopyTabPath(47)));
        last.step(true);
        assert_eq!(last.command(), Some(Command::CloseTabs(47, CloseScope::Others)));
        let mut middle = menu(1, 3, true);
        middle.selected = middle.hit((350., 95.));
        assert_eq!(middle.command(), Some(Command::CloseTabs(47, CloseScope::Right)));
    }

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
