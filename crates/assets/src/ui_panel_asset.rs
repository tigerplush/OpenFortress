use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

#[derive(Asset, Clone, Resource, TypePath)]
pub struct UiPanelAsset {
    pub image: Handle<Image>,
    pub slicer: TextureSlicer,
}

impl UiPanelAsset {
    const PATH: &'static str = "ui/panel-003.png";
}

impl FromWorld for UiPanelAsset {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        UiPanelAsset {
            image: asset_server
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.sampler = ImageSampler::nearest();
                })
                .load(UiPanelAsset::PATH),
            slicer: TextureSlicer {
                border: BorderRect::all(16.0),
                center_scale_mode: SliceScaleMode::Stretch,
                sides_scale_mode: SliceScaleMode::Stretch,
                max_corner_scale: 1.0,
            },
        }
    }
}
