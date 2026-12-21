pub mod animals;
pub mod building;
pub mod player;
pub mod textures;
pub mod ui;
pub mod world;

use bevy::prelude::*;
use bevy::window::WindowMode;

pub fn run_app() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.52, 0.72, 0.90)))
        .insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 0.5,
        })
        .insert_resource(world::Rng(0xA0761D6478BD642F))
        .insert_resource(world::Colliders::default())
        .insert_resource(world::WarmthPoints::default())
        .insert_resource(world::MushroomRespawns::default())
        .insert_resource(world::DayCycle::default())
        .insert_resource(world::Weather::default())
        .insert_resource(player::Inventory::default())
        .insert_resource(player::Equipment::default())
        .insert_resource(player::Stats::default())
        .insert_resource(player::PlayerState::default())
        .insert_resource(player::TouchState::default())
        .insert_resource(player::Actions::default())
        .insert_resource(player::Message::default())
        .insert_resource(ui::GameScreen::default())
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "WildSurvive 3D".to_string(),
                    resizable: false,
                    mode: WindowMode::BorderlessFullscreen,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_systems(
            Startup,
            (
                textures::setup_textures,
                world::setup_world,
                animals::setup_animals,
                player::setup_player,
                ui::setup_ui,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                player::input_system,
                player::move_player,
                player::survival_tick,
                player::combat_system,
                player::interact_system,
                animals::update_animals,
                world::regrow_system,
                world::bush_system,
            ),
        )
        .add_systems(
            Update,
            (
                world::update_environment,
                building::flicker_campfires,
                player::tool_view_system,
                player::torch_system,
                ui::button_handler,
                ui::panel_build_system,
                ui::screen_sync,
                ui::hud_update_system,
            ),
        );

    // MSAA can panic on some Android devices (see Bevy mobile example).
    #[cfg(target_os = "android")]
    app.insert_resource(Msaa::Off);

    app.run();
}

// `bevy_main` proc-macro generates the required Android/iOS entry boilerplate.
#[bevy_main]
fn main() {
    run_app();
}
