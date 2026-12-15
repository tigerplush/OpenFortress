use assets::{font_asset::FontAsset, sound_assets::SoundAsset, ui_panel_asset::UiPanelAsset};
use bevy::{
    color::palettes::css::{BLACK, WHITE},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};
use common::traits::AddNamedObserver;

#[derive(Component)]
pub enum UiButton {
    Menu(String),
}

impl UiButton {
    pub fn menu(label: impl Into<String>) -> Self {
        UiButton::Menu(label.into())
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            trigger_interaction_sound_effect.run_if(resource_exists::<SoundAsset>),
            trigger_interaction_color_change,
        ),
    )
    .add_named_observer(on_add_button, "on_add_button")
    .add_named_observer(
        on_pressed_trigger_sound_effect,
        "on_pressed_trigger_sound_effect",
    );
}

fn on_add_button(
    trigger: On<Add<UiButton>>,
    font_asset: Res<FontAsset>,
    panel_asset: Res<UiPanelAsset>,
    query: Query<&UiButton>,
    mut commands: Commands,
) {
    let button = query.get(trigger.entity).unwrap();
    match button {
        UiButton::Menu(label) => {
            commands.entity(trigger.entity).insert((
                ImageNode {
                    image: panel_asset.image.clone(),
                    image_mode: NodeImageMode::Sliced(panel_asset.slicer.clone()),
                    visual_box: VisualBox::PaddingBox,
                    ..default()
                },
                Node {
                    padding: UiRect::axes(Val::Px(48.0), Val::Px(8.0)),
                    ..default()
                },
                Button,
                Hovered::default(),
                children![(
                    Text::new(label),
                    TextFont {
                        font: FontSource::Handle(font_asset.font.clone()),
                        font_size: FontSize::Px(50.0),
                        ..default()
                    },
                    TextColor(BLACK.into()),
                )],
            ));
        }
    }
}

fn trigger_interaction_sound_effect(
    sound_assets: Res<SoundAsset>,
    query: Query<&Hovered, (Changed<Hovered>, With<Button>)>,
    mut commands: Commands,
) {
    for hovered in &query {
        if hovered.get() {
            let source = sound_assets.hover.clone();
            commands.spawn((
                Name::new("Button Sound"),
                AudioPlayer::new(source),
                PlaybackSettings::DESPAWN,
            ));
        }
    }
}

fn on_pressed_trigger_sound_effect(
    _trigger: On<Add<Pressed>>,
    sound_assets: Res<SoundAsset>,
    mut commands: Commands,
) {
    let source = sound_assets.press.clone();
    commands.spawn((
        Name::new("Button Sound"),
        AudioPlayer::new(source),
        PlaybackSettings::DESPAWN,
    ));
}

fn trigger_interaction_color_change(mut query: Query<(&mut ImageNode, &Hovered, Has<Pressed>)>) {
    for (mut node, hovered, pressed) in &mut query {
        let color = match (hovered.get(), pressed) {
            (_, true) => Color::srgba(0.7843137, 0.7843137, 0.7843137, 1.0),
            (true, false) => Color::srgba(0.9607843, 0.9607843, 0.9607843, 1.0),
            _ => WHITE.into(),
        };
        node.color = color;
    }
}
