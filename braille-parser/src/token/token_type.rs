#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TType {
    Letter,
    Number,
    Parenthesis,
    Whitespace,
    Unknown,
}
