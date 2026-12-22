//! This file contains all relevant functions and structs for the world
//! generation settings.

use bevy::{
    asset::RenderAssetUsages,
    color::{
        ColorCurve,
        palettes::css::{
            DARK_BLUE, DARK_RED, LIGHT_CYAN, LIGHT_GREEN, ORANGE, PINK, PURPLE, RED, WHITE, YELLOW,
        },
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// "Width" (Equatorial circumference) of the earth in m
const EARTH_WIDTH: u32 = 40_075_017;
/// "Height" (distance from pole to pole) of the earth in m
const EARTH_HEIGHT: u32 = 20_003_931;

/// Default world width in regions
pub const DEFAULT_WORLD_WIDTH: u32 = 100;
/// Default world height in regions
pub const DEFAULT_WORLD_HEIGHT: u32 = 100;

#[derive(Reflect)]
pub enum WorldSize {
    Custom(u32, u32),
}

impl WorldSize {
    fn as_extent3d(&self) -> Extent3d {
        match self {
            &WorldSize::Custom(width, height) => Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        }
    }
}

impl Default for WorldSize {
    fn default() -> Self {
        WorldSize::Custom(DEFAULT_WORLD_WIDTH, DEFAULT_WORLD_HEIGHT)
    }
}

struct TemperatureLayer;

impl TemperatureLayer {
    fn generate_preview_image(&self, size: Extent3d) -> Image {
        let dimension = TextureDimension::D2;
        let format = TextureFormat::Rgba8UnormSrgb;
        let asset_usage = RenderAssetUsages::all();
        let colors = [
            WHITE,
            PINK,
            PURPLE,
            DARK_BLUE,
            LIGHT_GREEN,
            YELLOW,
            ORANGE,
            RED,
            DARK_RED,
        ];
        let Ok(gradient) = ColorCurve::new(colors) else {
            return Image::new_uninit(size, dimension, format, asset_usage);
        };
        let mut data = Vec::new();
        for y in 0..size.height {
            // normalize height
            let height = y as f32 / (size.height - 1) as f32;
            let height = height * 2.0 - 1.0;

            let temperature = self.evaluate(height);
            let temperature = temperature / 2.0 + 0.5;
            let color = gradient.sample_clamped(temperature * gradient.domain().end());

            let mut line = color.to_u8_array().repeat(size.width as usize);
            data.append(&mut line);
        }
        Image::new(size, dimension, data, format, asset_usage)
    }

    /// Evaluates the temperature at a given point.
    /// 
    /// Input has to be normalized between [-1.0, 1.0].
    /// Output will be normalized between [-1.0, 1.0].
    fn evaluate(&self, y: f32) -> f32 {
        -2.0 * y.powi(2) + 1.0
    }
}

#[derive(Default, Reflect, Resource)]
#[reflect(Resource)]
pub struct WorldGenerationSettings {
    pub seed: u32,
    pub world_size: WorldSize,
}

impl WorldGenerationSettings {
    pub fn generate_preview_image(&self) -> Image {
        Image::new_uninit(
            self.world_size.as_extent3d(),
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::all(),
        )
    }

    pub fn generate_temperature_preview(&self) -> Image {
        TemperatureLayer.generate_preview_image(self.world_size.as_extent3d())
    }
}
