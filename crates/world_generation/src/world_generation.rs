use bevy::prelude::*;
use bevy_inspector_egui::{
    bevy_egui::{EguiContext, EguiPrimaryContextPass, PrimaryEguiContext},
    bevy_inspector, egui,
};
use common::states::AppState;
use map_generation::WorldGenerationSettings;

pub fn plugin(app: &mut App) {
    app.insert_resource(WorldGenerationSettings::default())
        .add_systems(OnEnter(AppState::WorldGeneration), setup)
        .add_systems(
            EguiPrimaryContextPass,
            inspector_ui.run_if(in_state(AppState::WorldGeneration)),
        );
}

fn setup(mut commands: Commands) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::WorldGeneration)));
}

fn inspector_ui(world: &mut World) {
    let mut egui_context = world
        .query_filtered::<&mut EguiContext, With<PrimaryEguiContext>>()
        .single(world)
        .expect("EguiContext not found")
        .clone();

    egui::Window::new("World Generation Settings").show(egui_context.get_mut(), |ui| {
        bevy_inspector::ui_for_resource::<WorldGenerationSettings>(world, ui);
        if let Some(mut next_state) = world.get_resource_mut::<NextState<AppState>>()
            && ui.button("Generate World").clicked()
        {
            next_state.set(AppState::MainGame);
        }
    });
}
