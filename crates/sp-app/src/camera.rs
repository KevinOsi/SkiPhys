//! Camera modes. Every mode follows the skier; "Orbit" lets the mouse swing around them.
//! "Skier-fixed" locks the camera to the skier, so the skier stays still on screen while the
//! hill and the turns move past.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::CameraOutputMode;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{EguiGlobalSettings, PrimaryEguiContext};

use crate::model::{Model, Playback};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CameraMode {
    /// Drag to swing around the skier, scroll to zoom.
    Orbit,
    /// Behind the skier, looking along the direction of travel.
    Chase,
    /// From the side of the slope, level with the skier.
    Side,
    /// From down the hill, looking up at the skier.
    Front,
    /// Straight down onto the slope.
    Top,
    /// From the skier's head, looking where the upper body faces.
    SkierView,
    /// Locked to the skier: they hold still on screen (facing the same way, at the same spot)
    /// and the hill turns and tilts under them. Drag to look from any side.
    SkierFixed,
}

/// Which way is up in the skier-fixed view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FixedLevel {
    /// Gravity stays vertical: the skier leans one way, then the other.
    Gravity,
    /// The lean line (from the feet's load point to the centre of mass) stays vertical: the
    /// skier stays upright and the snow tilts under them.
    Lean,
}

/// Which part of the skier stays at the same spot in the skier-fixed view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FixedHold {
    /// The centre of mass: the legs swing in and out under a still body.
    Com,
    /// The load point between the feet: the body moves over still feet.
    Feet,
}

impl CameraMode {
    pub const ALL: [CameraMode; 7] = [
        CameraMode::Orbit,
        CameraMode::Chase,
        CameraMode::Side,
        CameraMode::Front,
        CameraMode::Top,
        CameraMode::SkierView,
        CameraMode::SkierFixed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CameraMode::Orbit => "Orbit",
            CameraMode::Chase => "Chase",
            CameraMode::Side => "Side",
            CameraMode::Front => "Front",
            CameraMode::Top => "Top",
            CameraMode::SkierView => "Skier's eyes",
            CameraMode::SkierFixed => "Skier-fixed",
        }
    }

    /// Modes the mouse can swing around the skier.
    pub fn draggable(self) -> bool {
        matches!(self, CameraMode::Orbit | CameraMode::SkierFixed)
    }
}

#[derive(Resource)]
pub struct CameraRig {
    pub mode: CameraMode,
    /// Orbit angles around the skier (rad) and distance (m).
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    /// Skier-fixed view: what stays level and what stays put. The swing angles are separate
    /// from Orbit's, since they are measured from the skier's direction of travel.
    pub level: FixedLevel,
    pub hold: FixedHold,
    pub fixed_yaw: f32,
    pub fixed_pitch: f32,
    /// Smoothed focus point and chase direction, so the camera doesn't jitter.
    focus: Vec3,
    chase_dir: Vec3,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            mode: CameraMode::Orbit,
            yaw: 0.6,
            pitch: 0.35,
            distance: 7.0,
            level: FixedLevel::Gravity,
            hold: FixedHold::Com,
            fixed_yaw: 0.7,
            fixed_pitch: 0.2,
            focus: Vec3::ZERO,
            chase_dir: Vec3::Z,
        }
    }
}

/// The 3D camera (its viewport shrinks to the space the panels leave) and a separate full-window
/// camera that only draws the UI. If the UI lived on the 3D camera, shrinking that camera's
/// viewport would shrink the UI with it.
pub fn spawn_camera(mut commands: Commands, mut egui_settings: ResMut<EguiGlobalSettings>) {
    egui_settings.auto_create_primary_context = false;
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-6.0, 4.0, -6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
    ));
}

pub fn orbit_input(
    mut rig: ResMut<CameraRig>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    egui_input: Res<EguiWantsInput>,
) {
    if egui_input.wants_any_pointer_input() {
        return;
    }
    if buttons.pressed(MouseButton::Left) {
        let (dx, dy) = (motion.delta.x * 0.006, motion.delta.y * 0.006);
        match rig.mode {
            CameraMode::Orbit => {
                rig.yaw -= dx;
                rig.pitch = (rig.pitch + dy).clamp(-0.2, 1.5);
            }
            CameraMode::SkierFixed => {
                rig.fixed_yaw -= dx;
                rig.fixed_pitch = (rig.fixed_pitch + dy).clamp(-1.2, 1.5);
            }
            _ => {}
        }
    }
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    if lines != 0.0 {
        rig.distance = (rig.distance * (1.0 - 0.1 * lines)).clamp(1.5, 60.0);
    }
}

pub fn follow(
    time: Res<Time>,
    model: Res<Model>,
    pb: Res<Playback>,
    mut rig: ResMut<CameraRig>,
    mut cam: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(mut cam) = cam.single_mut() else {
        return;
    };
    let r = model.sample_at(pb.t);
    let pose = model.pose(&r);
    let com = model.to_world(add(r.ski, pose.com));
    let travel = model
        .dir_to_world([r.s.heading.sin(), r.s.heading.cos(), 0.0])
        .normalize_or_zero();
    let normal = model.dir_to_world([0.0, 0.0, 1.0]);
    let downhill = model.dir_to_world([0.0, 1.0, 0.0]);

    // Exponential smoothing; snap when the loop jumps back to the top.
    let k = 1.0 - (-8.0 * time.delta_secs()).exp();
    if rig.focus.distance(com) > 5.0 {
        rig.focus = com;
        rig.chase_dir = travel;
    } else {
        rig.focus = rig.focus.lerp(com, k);
        rig.chase_dir = rig.chase_dir.lerp(travel, k).normalize_or_zero();
    }
    let focus = rig.focus;
    let d = rig.distance;

    let (eye, target, up) = match rig.mode {
        CameraMode::Orbit => {
            let offset = Vec3::new(
                rig.yaw.sin() * rig.pitch.cos(),
                rig.pitch.sin(),
                -rig.yaw.cos() * rig.pitch.cos(),
            ) * d;
            (focus + offset, focus, Vec3::Y)
        }
        CameraMode::Chase => (
            focus - rig.chase_dir * d + normal * (0.25 * d),
            focus,
            Vec3::Y,
        ),
        CameraMode::Side => {
            let across = Vec3::X;
            (focus + across * d + normal * 0.8, focus, Vec3::Y)
        }
        CameraMode::Front => (focus + downhill * d + normal * 0.6, focus, Vec3::Y),
        CameraMode::Top => (focus + normal * (d * 1.8), focus, -downhill),
        CameraMode::SkierFixed => {
            // No smoothing: the frame is rebuilt from the skier every frame, so they stay put.
            let anchor = match rig.hold {
                FixedHold::Com => com,
                FixedHold::Feet => model.to_world(add(r.ski, pose.load_point)),
            };
            let up = match rig.level {
                FixedLevel::Gravity => Vec3::Y,
                FixedLevel::Lean => model
                    .dir_to_world(sub(pose.com, pose.load_point))
                    .normalize_or(Vec3::Y),
            };
            let forward = (travel - up * travel.dot(up)).normalize_or(Vec3::NEG_Z);
            let right = forward.cross(up);
            let (yaw, pitch) = (rig.fixed_yaw, rig.fixed_pitch);
            let offset = (right * yaw.sin() - forward * yaw.cos()) * pitch.cos() + up * pitch.sin();
            (anchor + offset * d, anchor, up)
        }
        CameraMode::SkierView => {
            let head = model.to_world(add(r.ski, pose.head));
            let facing = model.dir_to_world(pose.facing).normalize_or_zero();
            let eye = head + facing * 0.15;
            (eye, eye + facing * 5.0 - normal * 1.5, normal)
        }
    };
    *cam = Transform::from_translation(eye).looking_at(target, up);
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
