use std::mem::discriminant;

use bevy::prelude::*;
use bevy_inspector_egui::{
    bevy_egui::{EguiContext, EguiPrimaryContextPass, PrimaryEguiContext},
    egui,
};
use common::{states::AppState, traits::UiRoot};
use map_generation::{WorldGenerationSettings, WorldSize};

pub fn plugin(app: &mut App) {
    app.insert_resource(WorldGenerationSettings::default())
        .add_systems(OnEnter(AppState::WorldGeneration), setup)
        .add_systems(
            EguiPrimaryContextPass,
            handle_ui.run_if(in_state(AppState::WorldGeneration)),
        );
}

fn setup(
    mut images: ResMut<Assets<Image>>,
    world_generation_settings: Res<WorldGenerationSettings>,
    mut commands: Commands,
) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::WorldGeneration)));

    commands
        .ui_root()
        .insert(DespawnOnExit(AppState::WorldGeneration))
        .with_children(|parent| {
            parent.spawn(ImageNode {
                image: images.add(world_generation_settings.generate_preview_image(1280, 720)),
                ..default()
            });
        });
}

fn handle_ui(
    mut world_generation_settings: ResMut<WorldGenerationSettings>,
    context: Single<&mut EguiContext, With<PrimaryEguiContext>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let mut egui_context = context.into_inner().clone();
    egui::Window::new("World Generation Settings").show(egui_context.get_mut(), |ui| {
        ui.add(egui::DragValue::new(&mut world_generation_settings.seed).prefix("Seed: "));
        egui::ComboBox::from_label("World Size")
            .selected_text(world_generation_settings.world_size.label())
            .show_ui(ui, |ui| {
                for option in WorldSize::ALL {
                    let selected =
                        discriminant(&world_generation_settings.world_size) == discriminant(option);
                    if ui.selectable_label(selected, option.label()).clicked() && !selected {
                        world_generation_settings.world_size = *option;
                    }
                }
            });
        match &mut world_generation_settings.world_size {
            WorldSize::Earth => {}
            WorldSize::Custom(w, h) => {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(w).prefix("width: "));
                    ui.add(egui::DragValue::new(h).prefix("height: "));
                });
            }
        }
        if ui.button("Generate World").clicked() {
            next_state.set(AppState::MainGame);
        }
    });
}
