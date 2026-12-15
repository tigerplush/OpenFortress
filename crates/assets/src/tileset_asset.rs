use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

#[derive(Asset, Clone, Resource, TypePath)]
pub struct TilesetAsset {
    pub soil_tileset: Handle<Image>,
    pub fog_tileset: Handle<Image>,
    pub blocked_tileset: Handle<Image>,
    pub water_tileset: Handle<Image>,
    pub floor_tileset: Handle<Image>,
}

impl TilesetAsset {
    const SOIL_PATH: &'static str = "tilesets/tileset_soil.png";
    const FOG_PATH: &'static str = "tilesets/tileset_fog.png";
    const BLOCKED_PATH: &'static str = "tilesets/tileset_blocked.png";
    const WATER_PATH: &'static str = "tilesets/tileset_water.png";
    const FLOOR_PATH: &'static str = "tilesets/tileset_floors.png";
}

impl FromWorld for TilesetAsset {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        TilesetAsset {
            soil_tileset: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(TilesetAsset::SOIL_PATH),
            fog_tileset: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(TilesetAsset::FOG_PATH),
            water_tileset: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(TilesetAsset::WATER_PATH),
            blocked_tileset: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(TilesetAsset::BLOCKED_PATH),
            floor_tileset: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(TilesetAsset::FLOOR_PATH),
        }
    }
}
