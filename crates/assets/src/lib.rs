pub mod assets;
pub mod background_asset;
pub mod dwarf_sprite;
pub mod font_asset;
pub mod icon_asset;
pub mod resource_handles;
pub mod sound_assets;
pub mod tileset_asset;
pub mod ui_panel_asset;

pub use assets::plugin;
use bevy::{
    asset::{Asset, AssetPath, AssetServer, Handle},
    image::{ImageLoaderSettings, ImageSampler},
};

trait LoadPixelArt {
    fn load_pixel_art<'b, A: Asset>(&self, asset_path: impl Into<AssetPath<'b>>) -> Handle<A>;
}

impl LoadPixelArt for AssetServer {
    fn load_pixel_art<'b, A: Asset>(&self, asset_path: impl Into<AssetPath<'b>>) -> Handle<A> {
        self.load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(asset_path)
    }
}
