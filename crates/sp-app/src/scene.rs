//! The 3D scene: slope, snow grid, ski tracks, centre-of-mass path, and the posed skier.

use bevy::color::palettes::css;
use bevy::prelude::*;

use crate::model::{Model, Playback};

/// Which overlays are visible.
#[derive(Resource)]
pub struct Overlays {
    pub tracks: bool,
    pub com_path: bool,
    pub forces: bool,
    pub grid: bool,
}

impl Default for Overlays {
    fn default() -> Self {
        Self {
            tracks: true,
            com_path: true,
            forces: true,
            grid: true,
        }
    }
}

#[derive(Component)]
pub struct Slope;

/// Marker for line sets rebuilt when the run or the overlay choices change.
#[derive(Component)]
pub struct StaticLines;

/// One body part drawn as a capsule between two joints.
#[derive(Component)]
pub struct Bone {
    pub name: &'static str,
    /// Capsule length the mesh was built with.
    nominal: f32,
}

#[derive(Component)]
pub struct Ski(usize);

#[derive(Component)]
pub struct Head;

const SKI_WIDTH: f32 = 0.075;
const SKI_THICKNESS: f32 = 0.02;

pub fn setup(
    mut commands: Commands,
    model: Res<Model>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(ClearColor(Color::srgb(0.62, 0.75, 0.88)));

    // Snow.
    commands.spawn((
        Slope,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(120.0, 400.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.97, 1.0),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::default(),
    ));

    // Sun from behind and to the side, so the skier casts a readable shadow.
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(20.0, 40.0, -15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Body: one capsule per segment, built once from the first pose.
    let suit = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.25, 0.2),
        ..default()
    });
    let legs = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.2, 0.35),
        ..default()
    });
    let pole = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.2, 0.2),
        ..default()
    });
    let first = model.pose(&model.sample_at(0.0));
    for (name, a, b) in first.segments() {
        let len = model.dir_to_world(sub(b, a)).length();
        let (radius, mat) = match name {
            "trunk" => (0.14, suit.clone()),
            "pelvis" => (0.11, legs.clone()),
            "shoulders" => (0.07, suit.clone()),
            n if n.starts_with("thigh") => (0.075, legs.clone()),
            n if n.starts_with("shank") => (0.06, legs.clone()),
            n if n.starts_with("upper_arm") => (0.045, suit.clone()),
            n if n.starts_with("forearm") => (0.04, suit.clone()),
            n if n.starts_with("pole") => (0.009, pole.clone()),
            _ => (0.05, suit.clone()),
        };
        commands.spawn((
            Bone { name, nominal: len },
            Mesh3d(meshes.add(Capsule3d::new(radius, len))),
            MeshMaterial3d(mat),
            Transform::default(),
        ));
    }
    commands.spawn((
        Head,
        Mesh3d(meshes.add(Sphere::new(0.12))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.8, 0.2),
            ..default()
        })),
        Transform::default(),
    ));
    let ski_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.45, 0.85),
        ..default()
    });
    for i in 0..2 {
        commands.spawn((
            Ski(i),
            Mesh3d(meshes.add(Cuboid::new(
                SKI_WIDTH,
                SKI_THICKNESS,
                model.body.ski_length as f32,
            ))),
            MeshMaterial3d(ski_mat.clone()),
            Transform::default(),
        ));
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Keep the snow plane tilted to the current slope and centred under the run.
pub fn place_slope(model: Res<Model>, mut q: Query<&mut Transform, With<Slope>>) {
    if !model.is_changed() {
        return;
    }
    let a = model.slope() as f32;
    for mut t in &mut q {
        // Plane normal +Y → slope normal; plane +Z → downhill.
        t.rotation = Quat::from_rotation_x(a);
        t.translation = Vec3::new(0.0, -0.002, 0.0);
    }
}

/// Rebuild the static line sets (grid, tracks, CoM path) when the run changes.
pub fn rebuild_lines(
    mut commands: Commands,
    model: Res<Model>,
    overlays: Res<Overlays>,
    mut gizmo_assets: ResMut<Assets<GizmoAsset>>,
    existing: Query<Entity, With<StaticLines>>,
    mut built: Local<Option<(u32, [bool; 3])>>,
) {
    let key = (
        model.generation,
        [overlays.grid, overlays.tracks, overlays.com_path],
    );
    if *built == Some(key) {
        return;
    }
    *built = Some(key);
    for e in &existing {
        commands.entity(e).despawn();
    }

    let lift = |p: Vec3| p + model.dir_to_world([0.0, 0.0, 0.01]);
    let mut spawn = |gizmo: GizmoAsset, width: f32| {
        commands.spawn((
            StaticLines,
            Gizmo {
                handle: gizmo_assets.add(gizmo),
                line_config: GizmoLineConfig { width, ..default() },
                ..default()
            },
        ));
    };

    if overlays.grid {
        let mut g = GizmoAsset::new();
        let colour = Color::srgba(0.55, 0.65, 0.8, 0.5);
        let (o, run) = (model.origin, &model.run.samples);
        let (y0, y1) = (run[0].ski[1] - 20.0, run[run.len() - 1].ski[1] + 20.0);
        let step = 5.0;
        let mut y = (y0 / step).floor() * step;
        while y <= y1 {
            g.line(
                lift(model.to_world([o[0] - 40.0, y, 0.0])),
                lift(model.to_world([o[0] + 40.0, y, 0.0])),
                colour,
            );
            y += step;
        }
        let mut x = o[0] - 40.0;
        while x <= o[0] + 40.0 {
            g.line(
                lift(model.to_world([x, y0, 0.0])),
                lift(model.to_world([x, y1, 0.0])),
                colour,
            );
            x += step;
        }
        spawn(g, 1.0);
    }

    if overlays.tracks {
        // The two edges' tracks: ski centre ± half the stance across the direction of travel.
        let mut g = GizmoAsset::new();
        let w = 0.5 * model.body.stance_width;
        for side in [1.0, -1.0] {
            let pts: Vec<Vec3> = model
                .run
                .samples
                .iter()
                .step_by(4)
                .map(|r| {
                    let psi = r.s.heading;
                    let n = [psi.cos(), -psi.sin(), 0.0];
                    lift(model.to_world(add(r.ski, [side * w * n[0], side * w * n[1], 0.0])))
                })
                .collect();
            g.linestrip(pts, Color::srgb(0.45, 0.55, 0.7));
        }
        spawn(g, 2.5);
    }

    if overlays.com_path {
        // The centre of mass projected onto the snow: it crosses over the ski tracks.
        let mut g = GizmoAsset::new();
        let pts: Vec<Vec3> = model
            .run
            .samples
            .iter()
            .step_by(4)
            .map(|r| lift(model.to_world([r.com[0], r.com[1], 0.0])))
            .collect();
        g.linestrip(pts, Color::from(css::ORANGE));
        spawn(g, 2.0);
    }
}

/// Pose the skier for the current playback time.
#[allow(clippy::type_complexity)]
pub fn pose_skier(
    model: Res<Model>,
    pb: Res<Playback>,
    mut bones: Query<(&Bone, &mut Transform), (Without<Ski>, Without<Head>)>,
    mut skis: Query<(&Ski, &mut Transform), (Without<Bone>, Without<Head>)>,
    mut head: Query<&mut Transform, (With<Head>, Without<Bone>, Without<Ski>)>,
) {
    let r = model.sample_at(pb.t);
    let pose = model.pose(&r);
    let at = |p: [f64; 3]| model.to_world(add(r.ski, p));
    let segs = pose.segments();
    for (bone, mut t) in &mut bones {
        let Some((_, a, b)) = segs.iter().find(|(n, _, _)| *n == bone.name) else {
            continue;
        };
        let (a, b) = (at(*a), at(*b));
        let d = b - a;
        let len = d.length().max(1e-4);
        t.translation = (a + b) * 0.5;
        t.rotation = Quat::from_rotation_arc(Vec3::Y, d / len);
        t.scale = Vec3::new(1.0, len / bone.nominal.max(1e-4), 1.0);
    }
    for mut t in &mut head {
        t.translation = at(pose.head);
    }
    let fwd = model.dir_to_world(pose.ski_forward).normalize();
    let up = model.dir_to_world(pose.ski_normal).normalize();
    let right = up.cross(fwd).normalize();
    let rot = Quat::from_mat3(&Mat3::from_cols(right, up, fwd));
    for (ski, mut t) in &mut skis {
        t.translation = at(pose.ski_centre[ski.0]) + up * (SKI_THICKNESS * 0.5);
        t.rotation = rot;
    }
}

/// Per-frame overlays: force arrows at the centre of mass.
pub fn draw_forces(
    model: Res<Model>,
    pb: Res<Playback>,
    overlays: Res<Overlays>,
    mut gizmos: Gizmos,
) {
    if !overlays.forces {
        return;
    }
    let r = model.sample_at(pb.t);
    let pose = model.pose(&r);
    let at = |p: [f64; 3]| model.to_world(add(r.ski, p));
    let com = at(pose.com);
    let load = at(pose.load_point);
    let scale = 0.6; // metres per body weight
                     // Gravity: 1 BW straight down from the centre of mass.
    gizmos.arrow(com, com - Vec3::Y * scale, Color::from(css::DARK_GRAY));
    // The snow's push: g-load body weights, acting at the load point and pointing at the CoM.
    let dir = (com - load).normalize_or_zero();
    let total = r.s.g_load as f32 * scale;
    gizmos.line(load, com, Color::srgba(0.86, 0.08, 0.24, 0.35));
    gizmos.sphere(
        Isometry3d::from_translation(load),
        0.03,
        Color::from(css::CRIMSON),
    );
    // Split between the skis: outside share on the outside foot, the rest on the inside foot.
    let share = pose.angles.outside_share as f32;
    for i in 0..2 {
        let part = if i == pose.outside {
            share
        } else {
            1.0 - share
        };
        let foot = at(pose.ski_centre[i]);
        let colour = if i == pose.outside {
            Color::from(css::CRIMSON)
        } else {
            Color::from(css::SALMON)
        };
        gizmos.arrow(foot, foot + dir * total * part, colour);
    }
    // Centre of mass marker.
    gizmos.sphere(
        Isometry3d::from_translation(com),
        0.05,
        Color::from(css::ORANGE),
    );
}
