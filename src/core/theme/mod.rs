use implicit_clone::ImplicitClone;

#[derive(Default, Clone, ImplicitClone, Copy, PartialEq, Eq)]
pub enum ThemeKind {
    #[default]
    Dark,
}

pub struct Theme {
    pub bg_color: &'static str,
    pub border_color: &'static str,
    pub scrollbar: &'static str,
    pub box_shadow: &'static str,
    pub braille_font_family: &'static str,
    pub error_color: &'static str,
    pub font_color: &'static str,
    pub font_family: &'static str,
    pub highlight_color: &'static str,
    pub status_bg_color: &'static str,
}

impl ThemeKind {
    const DARK: Theme = Theme {
        bg_color: "#282c34",
        border_color: "#404653",
        scrollbar: "#505663 transparent",
        box_shadow: "0 0 5px 0 #232327",
        braille_font_family: "SimBraille",
        error_color: "#e06c75",
        font_color: "#c7cbd3",
        font_family: "JetBrainsMonoNerdFont",
        highlight_color: "#e5c07b",
        status_bg_color: "#30353e",
    };

    pub const fn cfg(self) -> &'static Theme {
        match self {
            Self::Dark => &Self::DARK,
        }
    }
}
