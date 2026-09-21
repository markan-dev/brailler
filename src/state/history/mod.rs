use im::Vector;
use implicit_clone::ImplicitClone;

#[derive(PartialEq, Clone, ImplicitClone, Debug)]
pub struct History<T, const CAP: usize>
where
    T: ImplicitClone + 'static,
{
    pub undo: Vector<T>,
    pub redo: Vector<T>,
}

impl<T, const CAP: usize> History<T, CAP>
where
    T: ImplicitClone + PartialEq,
{
    pub fn new(
        undo: impl IntoIterator<Item = T>,
        redo: impl IntoIterator<Item = T>,
    ) -> Self {
        let undo = undo.into_iter().take(CAP).collect();
        let redo = redo.into_iter().take(CAP).collect();
        Self { undo, redo }
    }

    pub fn push_undo(&mut self, entry: T) {
        if self.undo.last().is_none_or(|last| last != &entry) {
            self.undo.push_back(entry);
            if self.undo.len() > CAP {
                self.undo.pop_front();
            }
        }
    }

    pub fn push_redo(&mut self, entry: T) {
        if self.redo.last().is_none_or(|last| last != &entry) {
            self.redo.push_back(entry);
            if self.redo.len() > CAP {
                self.redo.pop_front();
            }
        }
    }

    pub fn back(&mut self, entry: T) -> Option<T> {
        self.undo.pop_back().inspect(|_| self.push_redo(entry))
    }

    pub fn forward(&mut self, entry: T) -> Option<T> {
        self.redo.pop_back().inspect(|_| self.push_undo(entry))
    }
}
