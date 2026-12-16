use bevy::prelude::*;
use noise::OpenSimplex;

const EARTH_SIZE: UVec2 = UVec2::new(40_075_000, 2 * 12_756_000);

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
    #[reflect(ignore)]
    pub noise: OpenSimplex,
}

impl WorldGenerationSettings {
    fn new(seed: u32, world_size: WorldSize) -> Self {
        WorldGenerationSettings {
            seed,
            world_size,
            noise: OpenSimplex::new(seed),
        }
    }

    pub fn generate_preview_image(&self, image_width: u32, image_height: u32) -> Image {
        // get world size in meters
        let (world_width, world_height) = (self.world_size.as_uvec2()).into();

//         let (world_width, world_height) = (self.world_size.as_uvec2()).into();

//         let max = world_width.max(world_height);
//         let wideness = world_width as f32 / max as f32;
//         let highness = world_height as f32 / max as f32;

//         let width = (wideness * (i16::MAX - 1) as f32) as u32 / 10;
//         let height = (highness * (i16::MAX - 1) as f32) as u32 / 10;
//         info!("{} by {}", width, height);

//         let data = {
//             let width = width as usize;
//             let height = height as usize;

//             let noise_map = PlaneMapBuilder::new(self.noise)
//                 .set_x_bounds(0.0, world_width as f64)
//                 .set_y_bounds(0.0, world_height as f64)
//                 .set_size(width, height)
//                 .build();

//             let mut data = Vec::with_capacity(width * height * 4);
//             for y in 0..height {
//                 for x in 0..width {
//                     let value = noise_map.get_value(x, y);
//                     let pixel = ((value * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
//                     data.push(pixel);
//                     data.push(pixel);
//                     data.push(pixel);
//                     data.push(255);
//                 }
//             }
//             data
//         };
//         Image::new(
//             Extent3d {
//                 width,
//                 height,
//                 depth_or_array_layers: 1,
//             },
//             TextureDimension::D2,
//             data,
//             TextureFormat::Rgba8UnormSrgb,
//             RenderAssetUsages::all(),
//         )

        Image::default_uninit()
    }
}

impl Default for WorldGenerationSettings {
    fn default() -> Self {
        WorldGenerationSettings::new(0, WorldSize::Earth)
    }
}
