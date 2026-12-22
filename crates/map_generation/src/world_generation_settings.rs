//! This file contains all relevant functions and structs for the world
//! generation settings.

use bevy::prelude::*;

#[derive(Default, Reflect, Resource)]
#[reflect(Resource)]
pub struct WorldGenerationSettings {
    pub seed: u32,
}
