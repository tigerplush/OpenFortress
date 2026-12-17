use bevy::{
    asset::RenderAssetUsages,
    color::palettes::css::{BLUE, GRAY, GREEN, YELLOW},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use common::traits::Remap;
use noise::{NoiseFn, OpenSimplex};

use crate::{biome::Biome, chunk::CHUNK_SIZE, noise_configuration::NoiseConfiguration};

const EARTH_SIZE: UVec2 = UVec2::new(40_075_017, 2 * 20_003_931);

#[derive(Clone, Copy, Debug, Default, Reflect)]
pub enum WorldSize {
    #[default]
    Earth,
    Custom(u32, u32),
}

impl WorldSize {
    pub const ALL: &'static [WorldSize] = &[WorldSize::Earth, WorldSize::Custom(100, 100)];

    pub fn label(&self) -> &'static str {
        match self {
            WorldSize::Earth => "Earth",
            WorldSize::Custom(_, _) => "Custom",
        }
    }

    pub fn as_uvec2(&self) -> UVec2 {
        match self {
            WorldSize::Custom(x, y) => UVec2::new(*x, *y),
            _ => EARTH_SIZE,
        }
    }
}

#[derive(Reflect, Resource)]
#[reflect(Resource)]
pub struct WorldGenerationSettings {
    pub seed: u32,
    pub world_size: WorldSize,
    pub land_cover: f64,
    #[reflect(ignore)]
    pub noise: OpenSimplex,
    pub elevation: NoiseConfiguration,
    pub temperature: NoiseConfiguration,
    pub humidity: NoiseConfiguration,
    biomes: Vec<Biome>,
}

impl WorldGenerationSettings {
    fn new(seed: u32, world_size: WorldSize, land_cover: f64) -> Self {
        let water_border = 2.0 * (1.0 - land_cover) - 1.0;
        info!("water_border is at {}", water_border);
        WorldGenerationSettings {
            seed,
            world_size,
            land_cover,
            noise: OpenSimplex::new(seed),
            elevation: NoiseConfiguration::default(),
            temperature: NoiseConfiguration::default(),
            humidity: NoiseConfiguration::default(),
            biomes: Vec::new(),
        }
    }

    pub fn reseed(&mut self) {
        self.noise = OpenSimplex::new(self.seed);
    }

    fn with_biome(mut self, biome: Biome) -> Self {
        self.biomes.push(biome);
        self
    }

    fn biome(&self, chunk_coordinates: IVec2) -> Biome {
        let chunk_value = self.noise.get(chunk_coordinates.as_dvec2().to_array());
        let water_border = 2.0 * (1.0 - self.land_cover) - 1.0;
        match chunk_value {
            v if v < water_border => Biome::new("Ocean", BLUE),
            v if v >= water_border && v < water_border + 0.1 => Biome::new("Beach", YELLOW),
            v if v >= water_border + 0.1 && v < 0.9 => Biome::new("Grasslands", GREEN),
            _ => Biome::new("Mountain", GRAY),
        }
    }

    fn biome_color(&self, world_coordinates: IVec2) -> Color {
        let chunk_coordinates = world_coordinates.div_euclid(CHUNK_SIZE.truncate().as_ivec2());
        self.biome(chunk_coordinates).color
    }

    pub fn generate_preview_image(&self, image_width: u32, image_height: u32) -> Image {
        // get world size in meters
        let (world_width, world_height) = (self.world_size.as_uvec2()).into();

        // if we assume that the preview image is smaller than the world,
        // we want to iterate over every pixel and find its responding color.

        let mut data = Vec::with_capacity(image_width as usize * image_height as usize * 4);
        for y in 0..image_height {
            // from the current pixel we try to find the actual position on the map
            let world_y = y.remap(0..image_height, 0..world_height);
            let world_y = (world_y as i64 - world_height as i64 / 2) as i32;
            for x in 0..image_width {
                let world_x = x.remap(0..image_width, 0..world_width);
                let world_x = (world_x as i64 - world_width as i64 / 2) as i32;
                let color = self.biome_color(IVec2::new(world_x, world_y));
                data.extend_from_slice(&color.to_srgba().to_u8_array());
            }
        }

        Image::new(
            Extent3d {
                width: image_width,
                height: image_height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::all(),
        )
    }
}

impl Default for WorldGenerationSettings {
    fn default() -> Self {
        WorldGenerationSettings::new(0, WorldSize::Earth, 0.292)
            .with_biome(Biome::new("Ocean", BLUE))
            .with_biome(Biome::new("Beach", YELLOW))
            .with_biome(Biome::new("Mountain", GRAY))
            .with_biome(Biome::new("Grasslands", GREEN))
    }
}
