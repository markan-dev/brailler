#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TType {
    Letter,
    Number,
    ParenL,
    ParenR,
    Verse,
    Whitespace,
    Unknown,
}
