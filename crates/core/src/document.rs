//! A draft with undo history and a record of what was last saved.

use crate::draft::Draft;

const HISTORY: usize = 300;

pub struct Document {
    draft: Draft,
    /// `None` when the draft exists only in memory, as after a crash.
    saved: Option<Draft>,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
    /// Draft as it was when the current pointer stroke began.
    stroke: Option<Draft>,
    revision: u64,
}

impl Document {
    pub fn new(draft: Draft) -> Self {
        Self {
            saved: Some(draft.clone()),
            draft,
            undo: Vec::new(),
            redo: Vec::new(),
            stroke: None,
            revision: 0,
        }
    }

    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    /// Changes whenever the draft does.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn is_dirty(&self) -> bool {
        self.saved.as_ref() != Some(&self.draft)
    }

    pub fn mark_unsaved(&mut self) {
        self.saved = None;
    }

    pub fn mark_saved(&mut self) {
        self.saved = Some(self.draft.clone());
    }

    /// Runs an edit as one undo step. Failed edits leave no trace.
    pub fn edit<R, E>(&mut self, f: impl FnOnce(&mut Draft) -> Result<R, E>) -> Result<R, E> {
        let before = self.draft.clone();
        match f(&mut self.draft) {
            Ok(r) => {
                if self.draft != before {
                    self.revision += 1;
                    if self.stroke.is_none() {
                        self.push(before);
                    }
                }
                Ok(r)
            }
            Err(e) => {
                self.draft = before;
                Err(e)
            }
        }
    }

    /// Groups edits until `end_stroke` into a single undo step.
    pub fn begin_stroke(&mut self) {
        if self.stroke.is_none() {
            self.stroke = Some(self.draft.clone());
        }
    }

    pub fn end_stroke(&mut self) {
        if let Some(before) = self.stroke.take()
            && before != self.draft
        {
            self.push(before);
        }
    }

    fn push(&mut self, before: Draft) {
        self.undo.push(before);
        if self.undo.len() > HISTORY {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        self.end_stroke();
        if let Some(d) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.draft, d));
            self.revision += 1;
        }
    }

    pub fn redo(&mut self) {
        self.end_stroke();
        if let Some(d) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.draft, d));
            self.revision += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(doc: &mut Document, i: usize, set: u64) {
        doc.edit(|d| {
            d.warp[i].set = set;
            Ok::<_, ()>(())
        })
        .unwrap();
    }

    #[test]
    fn stroke_is_one_step_and_dirty_tracks_content() {
        let mut doc = Document::new(Draft::new(4, 4, 4, 4));
        doc.begin_stroke();
        put(&mut doc, 0, 1);
        put(&mut doc, 1, 2);
        doc.end_stroke();
        assert!(doc.is_dirty());
        doc.undo();
        assert!(!doc.is_dirty() && !doc.can_undo());
        doc.redo();
        assert_eq!(doc.draft().warp[1].set, 2);
    }

    #[test]
    fn failed_edit_rolls_back() {
        let mut doc = Document::new(Draft::new(4, 4, 4, 4));
        let r = doc.edit(|d| {
            d.warp.clear();
            Err::<(), _>("no")
        });
        assert!(r.is_err());
        assert_eq!(doc.draft().warp.len(), 4);
        assert!(!doc.can_undo());
    }
}
