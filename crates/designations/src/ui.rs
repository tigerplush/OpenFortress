use bevy::prelude::*;
use bevy_inspector_egui::{
    bevy_egui::{EguiContext, PrimaryEguiContext},
    egui::{self, LayerId, Ui, UiBuilder},
};

use crate::{BrushSettings, MouseActions};

pub(crate) fn brushes(
    mut brush_settings: ResMut<BrushSettings>,
    mut context: Single<&mut EguiContext, With<PrimaryEguiContext>>,
) {
    let egui_context = context.get_mut();
    let mut ui = Ui::new(
        egui_context.clone(),
        "root_viewport".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(egui_context.viewport_rect()),
    );
    egui::Panel::bottom("brushes")
        .default_size(50.0)
        .show(&mut ui, |ui| {
            ui.heading("Brushes");

            if ui
                .selectable_label(brush_settings.current_action == MouseActions::Dig, "Dig")
                .clicked()
            {
                let new_action = match brush_settings.current_action {
                    MouseActions::Dig => MouseActions::None,
                    _ => MouseActions::Dig,
                };
                brush_settings.current_action = new_action;
            }
            ui.allocate_space(ui.available_size());
        });
}
