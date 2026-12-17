use std::cell::Cell;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Theme {
    #[default]
    Segue,
    DeepSea,
    MidnightPurple,
    MonochromeBeach,
    SlateTeal,
    ChocolateStack,
    WoodlandCamp,
}

impl Theme {
    pub const ALL: [Self; 7] = [
        Self::Segue,
        Self::DeepSea,
        Self::MidnightPurple,
        Self::MonochromeBeach,
        Self::SlateTeal,
        Self::ChocolateStack,
        Self::WoodlandCamp,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Segue => "segue",
            Self::DeepSea => "deep-sea",
            Self::MidnightPurple => "midnight-purple",
            Self::MonochromeBeach => "monochrome-beach",
            Self::SlateTeal => "slate-teal",
            Self::ChocolateStack => "chocolate-stack",
            Self::WoodlandCamp => "woodland-camp",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Segue => "Segue",
            Self::DeepSea => "Deep Sea",
            Self::MidnightPurple => "Midnight Purple",
            Self::MonochromeBeach => "Monochrome Beach",
            Self::SlateTeal => "Slate & Teal",
            Self::ChocolateStack => "Chocolate Stack",
            Self::WoodlandCamp => "Woodland Camp",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.id() == id)
    }

    pub fn apply(self) {
        ACTIVE.set(self);
    }

    pub fn active() -> Self {
        ACTIVE.get()
    }

    // Surface, raised surface, accent, text, control, border, control hover, scrim.
    pub const fn colors(self) -> [u32; 8] {
        match self {
            Self::Segue => [
                0x203c34, 0x344e41, 0xa3b18a, 0xdad7cd, 0x3a5a40, 0x588157, 0x406449, 0x071711,
            ],
            Self::DeepSea => [
                0x0d1b2a, 0x1b263b, 0xa8bad0, 0xe0e1dd, 0x415a77, 0x778da9, 0x4a607c, 0x0d1b2a,
            ],
            Self::MidnightPurple => [
                0x11001c, 0x220135, 0xd7a8fa, 0xf5e7ff, 0x3a015c, 0x754592, 0x4c1170, 0x190028,
            ],
            Self::MonochromeBeach => [
                0x353535, 0x284b63, 0xd9d9d9, 0xffffff, 0x3c6e71, 0x769598, 0x48797c, 0x252525,
            ],
            Self::SlateTeal => [
                0x222831, 0x30343c, 0x00adb5, 0xeeeeee, 0x393e46, 0x64727d, 0x444b55, 0x181e25,
            ],
            Self::ChocolateStack => [
                0x2d2424, 0x3d2d28, 0xe0c097, 0xf6e9d9, 0x5c3d2e, 0x8d6d5d, 0x694a3b, 0x251c1a,
            ],
            Self::WoodlandCamp => [
                0x283618, 0x354322, 0xdda15e, 0xfefae0, 0x515e30, 0x84905b, 0x606c38, 0x1c2812,
            ],
        }
    }
}

thread_local! {
    // All Segue windows share one preference and render on the GPUI thread.
    static ACTIVE: Cell<Theme> = const { Cell::new(Theme::Segue) };
}
