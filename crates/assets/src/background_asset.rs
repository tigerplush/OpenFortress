use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

#[derive(Asset, Clone, Resource, TypePath)]
pub struct MenuBackgroundAsset {
    pub sprite: Handle<Image>,
}

impl MenuBackgroundAsset {
    const PATH: &'static str = "ui/open_fortress_main_bg_cropped.png";
}

impl FromWorld for MenuBackgroundAsset {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        MenuBackgroundAsset {
            sprite: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(MenuBackgroundAsset::PATH),
        }
    }
}
