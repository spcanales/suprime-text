//! Searchable commands and open tabs, independent of the window and rendering.
use crate::{input::LineInput, window::Command};

pub struct Entry {
    pub label: String,
    pub detail: String,
    pub command: Command,
}

pub struct Picker {
    pub prompt: &'static str,
    pub input: LineInput,
    entries: Vec<Entry>,
    results: Vec<usize>,
    pub selected: usize,
}

impl Picker {
    pub fn tabs(entries: Vec<Entry>) -> Self {
        Self::new("Go to tab", entries)
    }

    pub fn commands() -> Self {
        use Command::*;
        let actions = [
            ("Switch Tab", SwitchTab, "Mod+P"),
            ("Open File", Open, "Mod+O"),
            ("New Tab", NewTab, "Mod+N"),
            ("Duplicate Lines", DuplicateLines, "Mod+Shift+D"),
            ("Trim Trailing Whitespace", TrimWhitespace, ""),
            ("Copy File Path", CopyPath, ""),
            ("Go to Line", GoToLine, "Ctrl+G"),
            ("Toggle Word Wrap", WordWrap, "Alt+Z"),
            ("Toggle Comment", ToggleComment, "Mod+/"),
            ("Find", Find, "Mod+F"),
            ("Find and Replace", FindReplace, if cfg!(target_os = "macos") { "Cmd+Alt+F" } else { "Ctrl+H" }),
            ("Format Document", Format, "Shift+Alt+F"),
            ("Select All Occurrences", SelectAllOccurrences, ""),
            ("Add Next Occurrence", AddNextOccurrence, "Mod+D"),
            ("Split Selection into Lines", SplitIntoLines, "Mod+Shift+L"),
            ("Add Caret Above", AddCaretAbove, ""),
            ("Add Caret Below", AddCaretBelow, ""),
            ("New Window", NewWindow, "Mod+Shift+N"),
            ("Save", Save, "Mod+S"),
            ("Save As", SaveAs, "Mod+Shift+S"),
            ("Undo", Undo, "Mod+Z"),
            ("Redo", Redo, "Mod+Shift+Z"),
            ("Zoom In", ZoomIn, "Mod+="),
            ("Zoom Out", ZoomOut, "Mod+-"),
            ("Reset Zoom", ZoomReset, "Mod+0"),
            ("Open Settings", Settings, "Mod+,"),
            ("About Suprime Text", About, ""),
        ];
        let primary = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
        let entries = actions
            .into_iter()
            .map(|(name, command, keys)| Entry {
                label: name.into(),
                detail: keys.replace("Mod", primary),
                command,
            })
            .collect();
        Self::new("Run command", entries)
    }

    fn new(prompt: &'static str, entries: Vec<Entry>) -> Self {
        Self {
            prompt,
            input: LineInput::default(),
            results: (0..entries.len()).collect(),
            entries,
            selected: 0,
        }
    }

    pub fn get(&self, index: usize) -> Option<&Entry> {
        self.results.get(index).map(|&i| &self.entries[i])
    }

    pub fn len(&self) -> usize {
        self.results.len()
    }

    pub fn step(&mut self, delta: isize) {
        self.selected = (self.selected as isize + delta).rem_euclid(self.len().max(1) as isize) as usize;
    }

    pub fn filter(&mut self) {
        let q = self.input.text.trim().to_lowercase();
        let mut ranked: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| {
                let label = entry.label.to_lowercase();
                let score = if q.is_empty() || label == q {
                    0
                } else if label.starts_with(&q) {
                    1
                } else if label.contains(&q) {
                    2
                } else if subsequence(&label, &q) {
                    3
                } else if matches!(entry.command, Command::Tab(_)) && entry.detail.to_lowercase().contains(&q)
                {
                    4
                } else {
                    return None;
                };
                Some((score, i))
            })
            .collect();
        ranked.sort_unstable();
        self.results = ranked.into_iter().map(|(_, i)| i).collect();
        self.selected = 0;
    }
}

fn subsequence(label: &str, query: &str) -> bool {
    let mut chars = label.chars();
    query.chars().all(|c| chars.any(|v| v == c))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands_filter_wrap_and_clear() {
        let mut p = Picker::commands();
        p.step(-1);
        assert_eq!(p.selected, p.len() - 1);
        p.input.insert("DuPLn");
        p.filter();
        assert_eq!(p.get(p.selected).unwrap().command, Command::DuplicateLines);
        p.input.insert("???");
        p.filter();
        p.step(-1);
        assert!(p.get(p.selected).is_none());
    }

    #[test]
    fn tabs_rank_names_before_folders_and_preserve_identity() {
        let mut p = Picker::tabs(vec![
            Entry { label: "file".into(), detail: "/café/".into(), command: Command::Tab(2) },
            Entry { label: "Café.rs".into(), detail: "/src/".into(), command: Command::Tab(7) },
        ]);
        p.input.insert("CAFÉ");
        p.filter();
        assert_eq!(p.get(0).unwrap().command, Command::Tab(7));
        assert_eq!(p.get(1).unwrap().command, Command::Tab(2));
    }
}
