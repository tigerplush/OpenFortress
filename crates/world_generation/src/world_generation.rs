use std::mem::discriminant;

use bevy::prelude::*;
use bevy_inspector_egui::{
    bevy_egui::{EguiContext, EguiPrimaryContextPass, PrimaryEguiContext},
    egui,
};
use common::{states::AppState, traits::UiRoot};
use map_generation::{WorldGenerationSettings, WorldSize};

#[derive(Resource)]
struct PreviewImageHandle(Handle<Image>);

#[derive(Message)]
struct RegeneratePreview;

pub fn plugin(app: &mut App) {
    app.insert_resource(WorldGenerationSettings::default())
        .add_message::<RegeneratePreview>()
        .add_systems(OnEnter(AppState::WorldGeneration), setup)
        .add_systems(
            EguiPrimaryContextPass,
            handle_ui.run_if(in_state(AppState::WorldGeneration)),
        )
        .add_systems(
            Update,
            regenerate_preview.run_if(in_state(AppState::WorldGeneration)),
        );
}

fn setup(
    mut images: ResMut<Assets<Image>>,
    world_generation_settings: Res<WorldGenerationSettings>,
    mut commands: Commands,
) {
    commands.spawn((Camera2d, DespawnOnExit(AppState::WorldGeneration)));

    let image = images.add(world_generation_settings.generate_preview_image(1280, 720));
    commands.insert_resource(PreviewImageHandle(image.clone()));

    commands
        .ui_root()
        .insert(DespawnOnExit(AppState::WorldGeneration))
        .with_children(|parent| {
            parent.spawn(ImageNode { image, ..default() });
        });
}

fn handle_ui(
    mut world_generation_settings: ResMut<WorldGenerationSettings>,
    context: Single<&mut EguiContext, With<PrimaryEguiContext>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut writer: MessageWriter<RegeneratePreview>,
) {
    let mut egui_context = context.into_inner().clone();

    let mut dirty = false;

    egui::Window::new("World Generation Settings").show(egui_context.get_mut(), |ui| {
        if ui
            .add(egui::DragValue::new(&mut world_generation_settings.seed).prefix("Seed: "))
            .changed()
        {
            dirty = true;
            world_generation_settings.reseed();
        }
        egui::ComboBox::from_label("World Size")
            .selected_text(world_generation_settings.world_size.label())
            .show_ui(ui, |ui| {
                for option in WorldSize::ALL {
                    let selected =
                        discriminant(&world_generation_settings.world_size) == discriminant(option);
                    if ui.selectable_label(selected, option.label()).clicked() && !selected {
                        world_generation_settings.world_size = *option;
                        dirty = true;
                    }
                }
            });
        dirty = dirty
            || ui
                .add(
                    egui::DragValue::new(&mut world_generation_settings.land_cover)
                        .range(0.0..=1.0)
                        .prefix("Land cover: "),
                )
                .changed();
        match &mut world_generation_settings.world_size {
            WorldSize::Earth => {}
            WorldSize::Custom(w, h) => {
                ui.horizontal(|ui| {
                    dirty = dirty || ui.add(egui::DragValue::new(w).prefix("width: ")).changed();
                    dirty = dirty || ui.add(egui::DragValue::new(h).prefix("height: ")).changed();
                });
            }
        }
        if ui.button("Generate World").clicked() {
            next_state.set(AppState::MainGame);
        }
    });

    if dirty {
        writer.write(RegeneratePreview);
    }
}

fn regenerate_preview(
    mut reader: MessageReader<RegeneratePreview>,
    mut images: ResMut<Assets<Image>>,
    preview_image_handle: Res<PreviewImageHandle>,
    world_generation_settings: Res<WorldGenerationSettings>,
) {
    if !reader.is_empty() {
        if let Some(mut image) = images.get_mut(&preview_image_handle.0) {
            *image = world_generation_settings.generate_preview_image(1280, 720);
        }
        reader.clear();
    }
}
