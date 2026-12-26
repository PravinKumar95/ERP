use gpui::{Hsla, rgb, rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

/// Color tokens aligned with farmiz's stone/blue/emerald palette.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub bg_canvas: Hsla,
    pub bg_surface: Hsla,
    pub bg_subtle: Hsla,
    #[allow(dead_code)]
    pub bg_hover: Hsla,
    pub bg_active: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_soft: Hsla,
    pub success: Hsla,
    pub success_soft: Hsla,
    pub warning: Hsla,
    pub warning_soft: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    pub danger_border: Hsla,
}

impl Theme {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    pub fn light() -> Self {
        Self {
            bg_canvas: rgb(0xfafaf9).into(),      // stone-50
            bg_surface: rgb(0xffffff).into(),     // white
            bg_subtle: rgb(0xf5f5f4).into(),      // stone-100
            bg_hover: rgb(0xe7e5e4).into(),       // stone-200
            bg_active: rgba(0x2563eb1a).into(),   // blue-600/10
            border: rgb(0xe7e5e4).into(),         // stone-200
            border_strong: rgb(0xd6d3d1).into(),  // stone-300
            text_primary: rgb(0x1c1917).into(),   // stone-900
            text_secondary: rgb(0x57534e).into(), // stone-600
            text_muted: rgb(0x78716c).into(),     // stone-500
            accent: rgb(0x2563eb).into(),         // blue-600
            accent_hover: rgb(0x1d4ed8).into(),   // blue-700
            accent_soft: rgb(0xeff6ff).into(),    // blue-50
            success: rgb(0x059669).into(),        // emerald-600
            success_soft: rgb(0xecfdf5).into(),   // emerald-50
            warning: rgb(0xd97706).into(),        // amber-600
            warning_soft: rgb(0xfffbeb).into(),   // amber-50
            danger: rgb(0xdc2626).into(),         // red-600
            danger_soft: rgb(0xfef2f2).into(),    // red-50
            danger_border: rgb(0xfecaca).into(),  // red-200
        }
    }

    pub fn dark() -> Self {
        Self {
            bg_canvas: rgb(0x0c0a09).into(),      // stone-950
            bg_surface: rgb(0x1c1917).into(),     // stone-900
            bg_subtle: rgb(0x292524).into(),      // stone-800
            bg_hover: rgb(0x44403c).into(),       // stone-700
            bg_active: rgba(0x3b82f62e).into(),   // blue-500/18
            border: rgb(0x292524).into(),         // stone-800
            border_strong: rgb(0x44403c).into(),  // stone-700
            text_primary: rgb(0xf5f5f4).into(),   // stone-100
            text_secondary: rgb(0xd6d3d1).into(), // stone-300
            text_muted: rgb(0xa8a29e).into(),     // stone-400
            accent: rgb(0x3b82f6).into(),         // blue-500
            accent_hover: rgb(0x60a5fa).into(),   // blue-400
            accent_soft: rgba(0x1e3a8a66).into(), // blue-900/40
            success: rgb(0x34d399).into(),        // emerald-400
            success_soft: rgba(0x064e3b66).into(),// emerald-900/40
            warning: rgb(0xfbbf24).into(),        // amber-400
            warning_soft: rgba(0x78350f66).into(),// amber-900/40
            danger: rgb(0xf87171).into(),         // red-400
            danger_soft: rgba(0x7f1d1d4d).into(), // red-950/30
            danger_border: rgba(0x7f1d1d99).into(), // red-900/60
        }
    }
}
