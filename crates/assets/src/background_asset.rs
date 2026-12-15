use bevy::prelude::*;

use crate::LoadPixelArt;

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
            sprite: asset_server.load_pixel_art(MenuBackgroundAsset::PATH),
        }
    }
}
