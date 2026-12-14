use crate::doc::{IconDocument, Layer, Style};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    AddLayer { layer: Layer },
    RemoveLayer { id: String },
    UpdateStyle { id: String, style: Style },
    TranslateLayer { id: String, dx: f32, dy: f32 },
    ToggleVisibility { id: String },
    SetArtboardSize { size: u32 },
    ReplaceDocument { doc: IconDocument },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub label: String,
    pub source: String,
    pub command: Command,
}

#[derive(Debug, Clone)]
pub struct CommandEngine {
    pub doc: IconDocument,
    undo_stack: Vec<(IconDocument, HistoryEntry)>,
    redo_stack: Vec<(IconDocument, HistoryEntry)>,
}

impl CommandEngine {
    pub fn new(doc: IconDocument) -> Self {
        Self {
            doc,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn execute(&mut self, source: impl Into<String>, label: impl Into<String>, command: Command) {
        let prev = self.doc.clone();
        Self::apply(&mut self.doc, &command);
        self.undo_stack.push((
            prev,
            HistoryEntry {
                label: label.into(),
                source: source.into(),
                command,
            },
        ));
        self.redo_stack.clear();
    }

    fn apply(doc: &mut IconDocument, command: &Command) {
        match command {
            Command::AddLayer { layer } => doc.layers.push(layer.clone()),
            Command::RemoveLayer { id } => doc.layers.retain(|l| l.id != *id),
            Command::UpdateStyle { id, style } => {
                if let Some(layer) = doc.layers.iter_mut().find(|l| l.id == *id) {
                    layer.style = style.clone();
                }
            }
            Command::TranslateLayer { id, dx, dy } => {
                if let Some(layer) = doc.layers.iter_mut().find(|l| l.id == *id) {
                    layer.shape.translate(*dx, *dy);
                }
            }
            Command::ToggleVisibility { id } => {
                if let Some(layer) = doc.layers.iter_mut().find(|l| l.id == *id) {
                    layer.visible = !layer.visible;
                }
            }
            Command::SetArtboardSize { size } => {
                doc.size = *size;
            }
            Command::ReplaceDocument { doc: next } => {
                *doc = next.clone();
            }
        }
    }

    pub fn undo(&mut self) -> bool {
        if let Some((prev, entry)) = self.undo_stack.pop() {
            let current = std::mem::replace(&mut self.doc, prev);
            self.redo_stack.push((current, entry));
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some((next, entry)) = self.redo_stack.pop() {
            let current = std::mem::replace(&mut self.doc, next);
            self.undo_stack.push((current, entry));
            true
        } else {
            false
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn recent_entries(&self, limit: usize) -> Vec<&HistoryEntry> {
        self.undo_stack
            .iter()
            .rev()
            .take(limit)
            .map(|(_, e)| e)
            .collect()
    }
}
