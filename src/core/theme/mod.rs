use gloo::utils::window;
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Clone, Copy, Serialize, Deserialize, Default)]
pub enum Theme {
    #[default]
    Auto,
    Dark,
    Light,
}

impl Theme {
    pub fn is_dark(self) -> bool {
        match self {
            Self::Auto => window()
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
                .is_some_and(|m| m.matches()),
            Self::Dark => true,
            Self::Light => false,
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Auto => "󱎖",
            Self::Dark => "",
            Self::Light => "",
        }
    }

    pub const fn cycle_next(self) -> Self {
        match self {
            Self::Auto => Self::Dark,
            Self::Dark => Self::Light,
            Self::Light => Self::Auto,
        }
    }
}
