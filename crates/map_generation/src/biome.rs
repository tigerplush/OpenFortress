use bevy::{color::palettes::css::WHITE, prelude::*};

#[derive(Reflect)]
pub struct Biome {
    pub name: String,
    pub color: Color,
}

impl Biome {
    pub fn uninit() -> Self {
        Biome::new("UNINIT", WHITE)
    }

    pub fn new(name: impl Into<String>, color: impl Into<Color>) -> Self {
        Biome {
            name: name.into(),
            color: color.into(),
        }
    }
}
