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
        Self {
            undo: Self::capped(undo),
            redo: Self::capped(redo),
        }
    }

    pub fn push_undo(&mut self, entry: T) {
        Self::push(&mut self.undo, entry);
    }

    pub fn push_redo(&mut self, entry: T) {
        Self::push(&mut self.redo, entry);
    }

    pub fn back(&mut self, entry: T) -> Option<T> {
        self.undo.pop_back().inspect(|_| self.push_redo(entry))
    }

    pub fn forward(&mut self, entry: T) -> Option<T> {
        self.redo.pop_back().inspect(|_| self.push_undo(entry))
    }

    fn capped(entries: impl IntoIterator<Item = T>) -> Vector<T> {
        entries.into_iter().take(CAP).collect()
    }

    fn push(stack: &mut Vector<T>, entry: T) {
        if stack.last() == Some(&entry) {
            return;
        }
        stack.push_back(entry);
        if stack.len() > CAP {
            stack.pop_front();
        }
    }
}
