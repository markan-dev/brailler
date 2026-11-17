use std::borrow::Cow;

use crate::token::TStyle;

pub type CowStr = Cow<'static, str>;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub enum TValue {
    Text(CowStr, TStyle),
    #[default]
    Unknown,
}
