//! This file contains all relevant functions and structs for the world
//! generation settings.

use bevy::{
    asset::RenderAssetUsages,
    color::{
        ColorCurve,
        palettes::css::{
            BLUE, DARK_BLUE, DARK_RED, LIGHT_GREEN, ORANGE, PINK, PURPLE, RED, WHITE, YELLOW,
        },
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use noise::{NoiseFn, OpenSimplex};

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
        let mut data = Vec::with_capacity(size.width as usize * size.height as usize * 4);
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

struct CachedElevationLayer {
    noise: OpenSimplex,
    scale: f64,
}

impl CachedElevationLayer {
    fn evaluate(&self, point: [f64; 2]) -> f64 {
        self.noise
            .get([point[0] / self.scale, point[1] / self.scale])
    }
}

#[derive(Reflect)]
pub struct ElevationLayer {
    pub scale: f64,
}

impl ElevationLayer {
    fn generate_preview_image(&self, seed: u32, size: Extent3d) -> Image {
        let dimension = TextureDimension::D2;
        let format = TextureFormat::Rgba8UnormSrgb;
        let asset_usage = RenderAssetUsages::all();

        let cached_elevation_layer = self.cache(seed);
        let mut data = Vec::with_capacity(size.width as usize * size.height as usize * 4);
        for y in 0..size.height {
            for x in 0..size.width {
                let value = cached_elevation_layer.evaluate([x as f64, y as f64]);

                let normalized_value = value / 2.0 + 0.5;
                let color = (normalized_value * 255.0) as u8;
                data.extend_from_slice(&[color, color, color, 255]);
            }
        }
        Image::new(size, dimension, data, format, asset_usage)
    }

    fn cache(&self, seed: u32) -> CachedElevationLayer {
        let scale = if self.scale == 0_f64 {
            f64::EPSILON
        } else {
            self.scale
        };
        CachedElevationLayer {
            noise: OpenSimplex::new(seed),
            scale,
        }
    }
}

impl Default for ElevationLayer {
    fn default() -> Self {
        ElevationLayer { scale: 25_f64 }
    }
}

#[derive(Default, Reflect, Resource)]
#[reflect(Resource)]
pub struct WorldGenerationSettings {
    pub seed: u32,
    pub world_size: WorldSize,
    pub elevation_layer: ElevationLayer,
}

impl WorldGenerationSettings {
    pub fn generate_preview_image(&self) -> Image {
        let size = self.world_size.as_extent3d();

        let mut data = Vec::with_capacity(size.width as usize * size.height as usize * 4);

        let cached_elevation = self.elevation_layer.cache(self.seed);
        let temperature_layer = TemperatureLayer;
        for y in 0..size.height {
            for x in 0..size.width {
                let normal_y = y as f32 / (size.height - 1) as f32 * 2.0 - 1.0;
                let temp = temperature_layer.evaluate(normal_y);
                let elevation = cached_elevation.evaluate([x as f64, y as f64]) as f32;
                data.extend_from_slice(&BLUE.to_u8_array());
            }
        }

        let dimension = TextureDimension::D2;
        let format = TextureFormat::Rgba8UnormSrgb;
        let asset_usage = RenderAssetUsages::default();

        Image::new(size, dimension, data, format, asset_usage)
    }

    pub fn generate_elevation_preview(&self) -> Image {
        self.elevation_layer
            .generate_preview_image(self.seed, self.world_size.as_extent3d())
    }

    pub fn generate_temperature_preview(&self) -> Image {
        TemperatureLayer.generate_preview_image(self.world_size.as_extent3d())
    }
}
