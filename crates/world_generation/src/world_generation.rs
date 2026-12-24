use bevy::prelude::*;
use bevy_inspector_egui::{
    bevy_egui::{EguiContext, EguiPrimaryContextPass, PrimaryEguiContext},
    bevy_inspector, egui,
};
use common::{states::AppState, traits::UiRoot};
use map_generation::WorldGenerationSettings;

#[derive(Resource)]
struct PreviewImageHandle(Handle<Image>);

#[derive(Default, Reflect, Resource)]
enum PreviewLayer {
    #[default]
    Final,
    Elevation,
    Temperature,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<PreviewLayer>()
        .insert_resource(WorldGenerationSettings::default())
        .add_systems(OnEnter(AppState::WorldGeneration), setup)
        .add_systems(
            Update,
            regenerate_preview_image.run_if(
                in_state(AppState::WorldGeneration).and_then(
                    resource_changed::<WorldGenerationSettings>
                        .or_else(resource_changed::<PreviewLayer>),
                ),
            ),
        )
        .add_systems(
            EguiPrimaryContextPass,
            inspector_ui.run_if(in_state(AppState::WorldGeneration)),
        );
}

fn setup(
    mut images: ResMut<Assets<Image>>,
    world_generation_settings: Res<WorldGenerationSettings>,
    mut commands: Commands,
) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::WorldGeneration)));

    let handle = images.add(world_generation_settings.generate_preview_image());

    commands.insert_resource(PreviewImageHandle(handle.clone()));

    commands.ui_root().insert((
        ImageNode {
            image: handle.clone(),
            ..default()
        },
        DespawnOnExit(AppState::WorldGeneration),
    ));
}

/// Regenerate the preview whenever the world generation settings changed.
/// This could be more efficient. Every drag will regenerate the preview.
/// Put actual regeneration on a 100ms timer, reset the timer when the settings
/// change and only regenerate preview when the timer ran out.
fn regenerate_preview_image(
    mut images: ResMut<Assets<Image>>,
    preview_layer: Res<PreviewLayer>,
    preview_image_handle: Res<PreviewImageHandle>,
    world_generation_settings: Res<WorldGenerationSettings>,
) {
    if let Some(mut image) = images.get_mut(&preview_image_handle.0) {
        *image = match *preview_layer {
            PreviewLayer::Final => world_generation_settings.generate_preview_image(),
            PreviewLayer::Elevation => world_generation_settings.generate_elevation_preview(),
            PreviewLayer::Temperature => world_generation_settings.generate_temperature_preview(),
        };
    }
}

fn inspector_ui(world: &mut World) {
    let mut egui_context = world
        .query_filtered::<&mut EguiContext, With<PrimaryEguiContext>>()
        .single(world)
        .expect("EguiContext not found")
        .clone();

    egui::Window::new("World Generation Settings").show(egui_context.get_mut(), |ui| {
        bevy_inspector::ui_for_resource::<WorldGenerationSettings>(world, ui);

        bevy_inspector::ui_for_resource::<PreviewLayer>(world, ui);

        if let Some(mut next_state) = world.get_resource_mut::<NextState<AppState>>()
            && ui.button("Generate World").clicked()
        {
            next_state.set(AppState::MainGame);
        }
    });
}
