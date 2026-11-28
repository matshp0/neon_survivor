use std::f32::consts::{FRAC_PI_2, TAU};
use bevy::core_pipeline::bloom::{Bloom, BloomPrefilter};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use rand::Rng;

use crate::components::*;
use crate::icons::UpgradeIcons;
use crate::meshes::GameAssets;
use crate::player::spawn_player_halo_child;

pub const CAMERA_HEIGHT: f32 = 32.0;
pub const CAMERA_Z_OFFSET: f32 = 9.5;
pub const ARENA_CLEAR_COLOR: Color = Color::srgb(0.086, 0.094, 0.145);
pub const MENU_CLEAR_COLOR: Color = Color::srgb(0.020, 0.012, 0.102); // #05031A


#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct GridGizmoGroup;

pub fn setup_camera_and_lighting(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut gizmo_config: ResMut<GizmoConfigStore>,
) {
    let (grid_cfg, _) = gizmo_config.config_mut::<GridGizmoGroup>();
    grid_cfg.line_width = 1.4;
    commands.insert_resource(ClearColor(Color::srgb(0.086, 0.094, 0.145)));
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.45, 0.58, 0.95),
        brightness: 320.0,
    });

    // Top-down 3D camera with subtle tilt so 3D geometry facets & height read crisply.
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Camera {
            hdr: true,
            ..default()
        },
        Tonemapping::AcesFitted,
        Bloom {
            intensity: 0.65,
            low_frequency_boost: 0.95,
            low_frequency_boost_curvature: 0.95,
            high_pass_frequency: 0.82,
            prefilter: BloomPrefilter {
                threshold: 1.0,
                threshold_softness: 0.35,
            },
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 40.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(0.0, CAMERA_HEIGHT, CAMERA_Z_OFFSET)
            .looking_at(Vec3::ZERO, Vec3::NEG_Z),
    ));

    // Angled directional key light so 3D facets show strong light/shadow contrast.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.85, 0.92, 1.0),
            illuminance: 6000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(18.0, 26.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Tokyo Night blue reflective floor plane that snaps beneath the player.
    let floor_mesh = meshes.add(Plane3d::default().mesh().size(180.0, 180.0));
    let floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.102, 0.114, 0.180),
        metallic: 0.25,
        perceptual_roughness: 0.55,
        ..default()
    });
    commands.spawn((
        ArenaFloor,
        Mesh3d(floor_mesh),
        MeshMaterial3d(floor_mat),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

pub fn update_camera_and_floor(
    time: Res<Time>,
    state: Res<State<GameState>>,
    mut run: ResMut<RunData>,
    player_q: Query<&Transform, (With<Player>, Without<MainCamera>, Without<ArenaFloor>)>,
    mut cam_q: Query<&mut Transform, (With<MainCamera>, Without<ArenaFloor>)>,
    mut floor_q: Query<&mut Transform, With<ArenaFloor>>,
) {
    let dt = time.delta_secs();
    run.screen_shake = (run.screen_shake - dt * 3.8).max(0.0);

    let Ok(mut cam_tf) = cam_q.get_single_mut() else {
        return;
    };

    if *state.get() == GameState::Title {
        let pitch = 2.90_f32.to_radians();
        cam_tf.translation = Vec3::new(0.0, 2.6, 16.0);
        cam_tf.look_at(
            Vec3::new(0.0, 2.6 + 156.0 * pitch.sin(), 16.0 - 156.0 * pitch.cos()),
            Vec3::Y,
        );
        return;
    }

    if *state.get() == GameState::ShipGallery {
        let desired = Vec3::new(0.0, 21.0, 9.2);
        let lerp_factor = 1.0 - (-8.0 * dt).exp();
        cam_tf.translation = cam_tf.translation.lerp(desired, lerp_factor);
        cam_tf.look_at(Vec3::new(0.0, 0.8, 0.5), Vec3::NEG_Z);
        if let Ok(mut floor_tf) = floor_q.get_single_mut() {
            floor_tf.translation.x = 0.0;
            floor_tf.translation.z = 0.0;
        }
        return;
    }

    let target = player_q
        .get_single()
        .map(|t| Vec3::new(t.translation.x, 0.0, t.translation.z))
        .unwrap_or(Vec3::ZERO);

    let mut desired = Vec3::new(target.x, CAMERA_HEIGHT, target.z + CAMERA_Z_OFFSET);
    if run.screen_shake > 0.001 {
        let mut rng = rand::thread_rng();
        let mag = run.screen_shake * run.screen_shake * 0.9;
        desired.x += rng.gen_range(-mag..mag);
        desired.z += rng.gen_range(-mag..mag);
    }

    let lerp_factor = 1.0 - (-10.0 * dt).exp();
    cam_tf.translation = cam_tf.translation.lerp(desired, lerp_factor);
    let look_target = Vec3::new(
        cam_tf.translation.x,
        0.0,
        cam_tf.translation.z - CAMERA_Z_OFFSET,
    );
    cam_tf.look_at(look_target, Vec3::NEG_Z);

    if let Ok(mut floor_tf) = floor_q.get_single_mut() {
        floor_tf.translation.x = (target.x / 4.0).floor() * 4.0;
        floor_tf.translation.z = (target.z / 4.0).floor() * 4.0;
    }
}

/// Renders the glowing infinite synthwave grid & diegetic player/gallery rings via Gizmos.
pub fn draw_neon_grid_and_rings(
    mut gizmos: Gizmos,
    mut grid_gizmos: Gizmos<GridGizmoGroup>,
    time: Res<Time>,
    state: Res<State<GameState>>,
    selected_ship: Res<SelectedShip>,
    cam_q: Query<&Transform, With<MainCamera>>,
    player_q: Query<(&Transform, &Player)>,
    lightning_q: Query<&LightningBoltVisual>,
) {
    // Main Menu uses real 3D perspective floor grid ribbons (rendered by meshes in TitleSceneEntity)
    if *state.get() == GameState::Title {
        return;
    }

    let center = if *state.get() == GameState::ShipGallery {
        Vec2::ZERO
    } else if let Ok((p_tf, _)) = player_q.get_single() {
        Vec2::new(p_tf.translation.x, p_tf.translation.z)
    } else if let Ok(c_tf) = cam_q.get_single() {
        Vec2::new(c_tf.translation.x, c_tf.translation.z - CAMERA_Z_OFFSET)
    } else {
        Vec2::ZERO
    };

    let spacing = 1.8;
    let half_cells = 36i32;
    let base_x = (center.x / spacing).floor() as i32;
    let base_z = (center.y / spacing).floor() as i32;

    let min_x = (base_x - half_cells) as f32 * spacing;
    let max_x = (base_x + half_cells) as f32 * spacing;
    let min_z = (base_z - half_cells) as f32 * spacing;
    let max_z = (base_z + half_cells) as f32 * spacing;

    let y = 0.03;
    // Crisp, non-blooming light blue grid lines (linear channels kept below bloom threshold).
    let grid_color = Color::linear_rgba(0.18, 0.52, 0.88, 1.0);

    for ix in (base_x - half_cells)..=(base_x + half_cells) {
        let x = ix as f32 * spacing;
        grid_gizmos.line(Vec3::new(x, y, min_z), Vec3::new(x, y, max_z), grid_color);
    }

    for iz in (base_z - half_cells)..=(base_z + half_cells) {
        let z = iz as f32 * spacing;
        grid_gizmos.line(Vec3::new(min_x, y, z), Vec3::new(max_x, y, z), grid_color);
    }

    // Showroom pedestal rings in Ship Gallery mode
    if *state.get() == GameState::ShipGallery {
        let rot = Quat::from_rotation_x(FRAC_PI_2);
        let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 4.5).sin();
        for (idx, &kind) in PlayerShipKind::ALL.iter().enumerate() {
            let p = gallery_slot_pos(idx);
            let ground = Vec3::new(p.x, 0.08, p.y);
            if kind == selected_ship.kind {
                gizmos.circle(
                    Isometry3d::new(ground, rot),
                    1.75,
                    Color::linear_rgba(0.18, 2.2, 2.8, 1.0),
                );
                gizmos.circle(
                    Isometry3d::new(ground, rot),
                    2.05 + pulse * 0.14,
                    Color::srgba(0.25, 0.96, 1.0, 0.45 + 0.35 * pulse),
                );
            } else {
                gizmos.circle(
                    Isometry3d::new(ground, rot),
                    1.55,
                    Color::srgba(0.65, 0.35, 0.90, 0.30),
                );
            }
        }
    } else if *state.get() != GameState::Title {
        // Diegetic dash-ready ring beneath the player during active gameplay.
        if let Ok((p_tf, player)) = player_q.get_single() {
            let ground = Vec3::new(p_tf.translation.x, 0.08, p_tf.translation.z);
            let rot = Quat::from_rotation_x(FRAC_PI_2);

            // Inner player core aura ring (brightens when Dash is ready)
            let dash_ready = player.dash_cooldown <= 0.0;
            let aura_color = if dash_ready {
                Color::srgba(0.1, 1.0, 1.0, 0.65)
            } else {
                Color::srgba(0.15, 0.35, 0.55, 0.35)
            };
            gizmos.circle(Isometry3d::new(ground, rot), 1.15, aura_color);
        }
    }

    // Draw glowing jagged 3D lightning arcs (tier-colored: Cyan -> Hyper Violet -> Blazing Solar Gold!)
    for bolt in lightning_q.iter() {
        let alpha = (bolt.lifetime / bolt.max_lifetime).clamp(0.0, 1.0);
        let (core_color, halo_color, spread) = match bolt.tier {
            0 => (
                Color::srgba(0.65, 0.98, 1.0, alpha),
                Color::srgba(0.15, 0.88, 1.0, alpha * 0.65),
                0.08,
            ),
            1 => (
                Color::srgba(0.98, 0.84, 1.0, alpha),
                Color::srgba(0.86, 0.24, 1.0, alpha * 0.82),
                0.13,
            ),
            _ => (
                Color::srgba(1.0, 0.98, 0.80, alpha),
                Color::srgba(1.0, 0.80, 0.16, alpha * 0.92),
                0.18,
            ),
        };
        for seg in bolt.points.windows(2) {
            gizmos.line(seg[0], seg[1], core_color);
            gizmos.line(
                seg[0] + Vec3::new(spread, spread, 0.0),
                seg[1] + Vec3::new(-spread, spread, 0.0),
                halo_color,
            );
            if bolt.tier >= 1 {
                gizmos.line(
                    seg[0] + Vec3::new(-spread, -spread * 0.5, spread),
                    seg[1] + Vec3::new(spread, -spread * 0.5, -spread),
                    halo_color,
                );
            }
        }
    }
}
