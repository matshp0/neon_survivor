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

/// Spawns the 3D Synthwave Horizon scene behind the Main Menu (sky, stars, striped sun,
/// horizon glow, dark perspective floor, hovering selectable hero ship, distant wireframe enemies).
pub fn spawn_title_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clear_color: ResMut<ClearColor>,
    mut gizmo_config: ResMut<GizmoConfigStore>,
    assets: Res<GameAssets>,
    icons: Res<UpgradeIcons>,
    selected_ship: Res<SelectedShip>,
    mut floor_q: Query<&mut Visibility, With<ArenaFloor>>,
    mut cam_q: Query<&mut Transform, With<MainCamera>>,
) {
    clear_color.0 = MENU_CLEAR_COLOR;
    let (grid_cfg, _) = gizmo_config.config_mut::<GridGizmoGroup>();
    grid_cfg.line_width = 2.0;

    for mut vis in floor_q.iter_mut() {
        *vis = Visibility::Hidden;
    }

    // Frame camera immediately on entry so there is no jump on frame 0
    if let Ok(mut cam_tf) = cam_q.get_single_mut() {
        let pitch = 2.90_f32.to_radians();
        cam_tf.translation = Vec3::new(0.0, 2.6, 16.0);
        cam_tf.look_at(
            Vec3::new(0.0, 2.6 + 156.0 * pitch.sin(), 16.0 - 156.0 * pitch.cos()),
            Vec3::Y,
        );
    }

    // 1. Sky backdrop quad with gradient (#05031A -> #120733 -> #2B0B4A) and 12 stars
    let sky_mesh = meshes.add(Rectangle::new(340.0, 118.0));
    let sky_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(icons.menu_sky.clone()),
        unlit: true,
        ..default()
    });
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(sky_mesh),
        MeshMaterial3d(sky_mat),
        Transform::from_xyz(0.0, 10.55, -142.0),
    ));

    // 2. Striped synthwave gradient sun (#FFE66B -> #FF8A3D -> #FF2BD6) with HDR bloom
    let sun_mesh = meshes.add(Rectangle::new(49.0, 49.0));
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.0, 0.0, 1.0),
        base_color_texture: Some(icons.menu_sun.clone()),
        emissive: LinearRgba::rgb(2.35, 2.35, 2.35),
        emissive_texture: Some(icons.menu_sun.clone()),
        alpha_mode: AlphaMode::Blend,
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        ..default()
    });
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(sun_mesh),
        MeshMaterial3d(sun_mat),
        Transform::from_xyz(47.0, 17.4, -135.0),
    ));

    // 3. Dark indigo perspective floor (#0A0420) ending cleanly at the horizon z = -132
    let menu_floor_mesh = meshes.add(Plane3d::default().mesh().size(360.0, 150.0));
    let menu_floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.039, 0.016, 0.125),
        unlit: true,
        ..default()
    });
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(menu_floor_mesh),
        MeshMaterial3d(menu_floor_mat),
        Transform::from_xyz(0.0, 0.0, -57.0),
    ));

    // 3b. True 3D perspective floor grid ribbons (naturally grow wider closer to the camera!)
    let grid_step = 3.8_f32;
    let grid_x_extent = 148.0_f32;
    let grid_z_near = 18.0_f32;
    let grid_z_far = -131.5_f32;
    let grid_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.12, 0.70),
        emissive: LinearRgba::rgb(1.20, 0.03, 0.90),
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    });

    // Static longitudinal receding ribbons
    let long_grid_mesh = meshes.add(build_menu_longitudinal_grid(
        grid_step,
        grid_x_extent,
        grid_z_near,
        grid_z_far,
        0.058,
        0.025,
    ));
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(long_grid_mesh),
        MeshMaterial3d(grid_mat.clone()),
    ));

    // Scrolling transverse bars (slight vertical lip keeps distant bars crisp while widening strongly up close)
    let trans_grid_mesh = meshes.add(build_menu_transverse_grid(
        grid_step,
        grid_x_extent,
        grid_z_near,
        grid_z_far - grid_step,
        0.060,
        0.048,
        0.025,
    ));
    commands.spawn((
        TitleSceneEntity,
        TitleMenuGridScroll { step: grid_step },
        Mesh3d(trans_grid_mesh),
        MeshMaterial3d(grid_mat),
    ));

    // 4. Far horizon haze fade (#2B0B4A -> transparent) softening distant perspective grid lines
    let haze_mesh = meshes.add(Plane3d::default().mesh().size(360.0, 52.0));
    let haze_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(icons.menu_haze.clone()),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(haze_mesh),
        MeshMaterial3d(haze_mat),
        Transform::from_xyz(0.0, 0.085, -106.0),
    ));

    // 5. Luminous glowing horizon line (#FF5CE1 + #FF2BD6 bloom)
    let horizon_mesh = meshes.add(Cuboid::new(360.0, 0.16, 0.16));
    let horizon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.36, 0.88),
        emissive: LinearRgba::rgb(6.2, 0.85, 5.0),
        ..default()
    });
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(horizon_mesh),
        MeshMaterial3d(horizon_mat),
        Transform::from_xyz(0.0, 0.11, -132.0),
    ));

    // 6. Soft cyan radial hover glow pool on the floor beneath the hero player ship
    let glow_mesh = meshes.add(Plane3d::default().mesh().size(8.8, 5.4));
    let glow_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(icons.menu_hover_glow.clone()),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        TitleSceneEntity,
        Mesh3d(glow_mesh),
        MeshMaterial3d(glow_mat),
        Transform::from_xyz(11.67, 0.088, -21.03),
    ));

    // 7. Hero selectable 3D player ship hovering on the right in front of the lower sun
    let ship_kind = selected_ship.kind;
    let (solid_mesh, edge_mesh) = assets.player_ship_meshes(ship_kind);
    let hero_base = Vec3::new(11.74, 4.25, -21.03);
    commands
        .spawn((
            TitleSceneEntity,
            TitleHeroShip {
                displayed_kind: ship_kind,
                base_pos: hero_base,
            },
            Mesh3d(solid_mesh),
            MeshMaterial3d(assets.mat_menu_ship_body.clone()),
            Transform::from_translation(hero_base)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2 - 0.16))
                .with_scale(Vec3::splat(2.35)),
        ))
        .with_children(|parent| {
            parent.spawn((
                TitleHeroEdgeChild,
                Mesh3d(edge_mesh),
                MeshMaterial3d(assets.mat_menu_ship_edge.clone()),
            ));
            if ship_kind == PlayerShipKind::HaloedSpear {
                spawn_player_halo_child(parent, &assets);
            }
        });

    // Dedicated cyan rim light illuminating the hero ship's dark 3D facets
    commands.spawn((
        TitleSceneEntity,
        PointLight {
            color: Color::srgb(0.20, 0.92, 1.0),
            intensity: 260_000.0,
            range: 30.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(10.0, 6.8, -15.5),
    ));
}

fn build_quad_strip_mesh(quads: &[([Vec3; 4], Vec3)]) -> Mesh {
    let mut positions = Vec::with_capacity(quads.len() * 4);
    let mut normals = Vec::with_capacity(quads.len() * 4);
    let mut uvs = Vec::with_capacity(quads.len() * 4);
    let mut indices = Vec::with_capacity(quads.len() * 6);

    for (i, &(verts, normal)) in quads.iter().enumerate() {
        let base = (i * 4) as u32;
        for v in verts {
            positions.push([v.x, v.y, v.z]);
            normals.push([normal.x, normal.y, normal.z]);
        }
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_menu_longitudinal_grid(
    step: f32,
    x_extent: f32,
    z_near: f32,
    z_far: f32,
    width: f32,
    y: f32,
) -> Mesh {
    let half_x = (x_extent / step) as i32;
    let hw = width * 0.5;
    let mut quads = Vec::with_capacity((half_x * 2 + 1) as usize);
    for ix in -half_x..=half_x {
        let x = ix as f32 * step;
        // CCW facing +Y
        quads.push((
            [
                Vec3::new(x - hw, y, z_far),
                Vec3::new(x - hw, y, z_near),
                Vec3::new(x + hw, y, z_near),
                Vec3::new(x + hw, y, z_far),
            ],
            Vec3::Y,
        ));
    }
    build_quad_strip_mesh(&quads)
}

fn build_menu_transverse_grid(
    step: f32,
    x_extent: f32,
    z_near: f32,
    z_far: f32,
    depth: f32,
    height: f32,
    y: f32,
) -> Mesh {
    let hd = depth * 0.5;
    let y_top = y + height;
    let mut quads = Vec::new();
    let mut z = z_far;
    while z <= z_near {
        // Top face (+Y)
        quads.push((
            [
                Vec3::new(-x_extent, y_top, z - hd),
                Vec3::new(-x_extent, y_top, z + hd),
                Vec3::new(x_extent, y_top, z + hd),
                Vec3::new(x_extent, y_top, z - hd),
            ],
            Vec3::Y,
        ));
        // Front vertical lip (+Z, facing camera so distant lines stay crisp while widening near camera)
        quads.push((
            [
                Vec3::new(-x_extent, y_top, z + hd),
                Vec3::new(-x_extent, y, z + hd),
                Vec3::new(x_extent, y, z + hd),
                Vec3::new(x_extent, y_top, z + hd),
            ],
            Vec3::Z,
        ));
        z += step;
    }
    build_quad_strip_mesh(&quads)
}

pub fn animate_title_scene(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    selected_ship: Res<SelectedShip>,
    mut menu_state: ResMut<TitleMenuState>,
    mut hero_q: Query<
        (Entity, &mut Transform, &mut Mesh3d, &mut TitleHeroShip),
        (Without<TitleHeroEdgeChild>, Without<TitleMenuGridScroll>),
    >,
    mut edge_q: Query<
        &mut Mesh3d,
        (
            With<TitleHeroEdgeChild>,
            Without<TitleHeroShip>,
            Without<TitleMenuGridScroll>,
        ),
    >,
    halo_q: Query<Entity, With<PlayerHaloRing>>,
    mut grid_scroll_q: Query<(&mut Transform, &TitleMenuGridScroll), Without<TitleHeroShip>>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();

    // Scroll transverse 3D floor grid bars smoothly toward the camera
    for (mut grid_tf, scroll) in grid_scroll_q.iter_mut() {
        grid_tf.translation.z = (t * 2.6).rem_euclid(scroll.step);
    }

    // Smoothly spring carousel slide & yaw kick back to rest
    let spring = (-11.0 * dt).exp();
    menu_state.carousel_slide_offset *= spring;
    menu_state.carousel_yaw_kick *= spring;

    if let Ok((hero_ent, mut tf, mut solid_mesh, mut hero)) = hero_q.get_single_mut() {
        // Hot-swap the 3D hero ship mesh whenever the user scrolls left/right through models
        if hero.displayed_kind != selected_ship.kind {
            hero.displayed_kind = selected_ship.kind;
            let (new_solid, new_edges) = assets.player_ship_meshes(selected_ship.kind);
            solid_mesh.0 = new_solid;
            for mut em in edge_q.iter_mut() {
                em.0 = new_edges.clone();
            }
            for h_ent in halo_q.iter() {
                commands.entity(h_ent).despawn_recursive();
            }
            if selected_ship.kind == PlayerShipKind::HaloedSpear {
                commands.entity(hero_ent).with_children(|parent| {
                    spawn_player_halo_child(parent, &assets);
                });
            }
        }

        // Hover bob (±0.22 world units over 2.4s) + slow 360° yaw per 12s + upright pitch
        let bob = (t * TAU / 2.4).sin() * 0.22;
        tf.translation.x = hero.base_pos.x + menu_state.carousel_slide_offset;
        tf.translation.y = hero.base_pos.y + bob;
        tf.translation.z = hero.base_pos.z;

        let yaw = t * (TAU / 12.0) + menu_state.carousel_yaw_kick;
        tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(FRAC_PI_2 - 0.16);

        // Subtle scale pop while sliding into place
        let pop = 1.0 - (menu_state.carousel_slide_offset.abs() * 0.04).min(0.16);
        tf.scale = Vec3::splat(2.35 * pop);
    }
}

pub fn cleanup_title_scene(
    mut commands: Commands,
    mut clear_color: ResMut<ClearColor>,
    mut gizmo_config: ResMut<GizmoConfigStore>,
    mut ui_scale: ResMut<UiScale>,
    scene_q: Query<Entity, With<TitleSceneEntity>>,
    mut floor_q: Query<&mut Visibility, With<ArenaFloor>>,
) {
    for ent in scene_q.iter() {
        commands.entity(ent).despawn_recursive();
    }
    clear_color.0 = ARENA_CLEAR_COLOR;
    let (grid_cfg, _) = gizmo_config.config_mut::<GridGizmoGroup>();
    grid_cfg.line_width = 1.4;
    ui_scale.0 = 1.0;

    for mut vis in floor_q.iter_mut() {
        *vis = Visibility::Visible;
    }
}

/// World XZ coordinates for each of the 8 ships in the 4x2 3D Ship Gallery showroom.
pub fn gallery_slot_pos(index: usize) -> Vec2 {
    let col = (index % 4) as f32;
    let row = (index / 4) as f32;
    Vec2::new((col - 1.5) * 4.8, -2.5 + row * 4.9)
}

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
