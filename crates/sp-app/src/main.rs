//! SkiPhys viewer: a skier carving linked turns, looping, with cameras, playback and charts.

mod camera;
mod model;
mod plane;
mod scene;
mod ui;

use bevy::prelude::*;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "SkiPhys".into(),
                // Web: draw into the page's canvas and fill its parent.
                canvas: Some("#skiphys".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .insert_resource(model::Model::new())
        .init_resource::<model::Playback>()
        .init_resource::<camera::CameraRig>()
        .init_resource::<scene::Overlays>()
        .init_resource::<ui::Layout>()
        .add_systems(Startup, (scene::setup, camera::spawn_camera))
        .add_systems(
            Update,
            (
                model::advance_clock,
                scene::place_slope,
                scene::rebuild_lines,
                scene::pose_skier,
                scene::draw_forces,
                camera::orbit_input,
                camera::follow,
            )
                .chain(),
        )
        .add_systems(EguiPrimaryContextPass, ui::ui)
        .run();
}
