mod arena;
mod audio;
mod components;
mod enemies;
mod icons;
mod meshes;
mod pickups;
mod player;
mod ui;
mod weapons;

use std::f32::consts::TAU;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};

use crate::arena::*;
use crate::audio::*;
use crate::components::*;
use crate::enemies::*;
use crate::icons::*;
use crate::meshes::*;
use crate::pickups::*;
use crate::player::*;
use crate::ui::*;
use crate::weapons::*;

#[derive(Component)]
struct GalleryShowcaseShip {
    kind: PlayerShipKind,
    index: usize,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "NEON SURVIVOR // 3D".into(),
                resolution: WindowResolution::new(1280.0, 800.0),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .init_state::<GameState>()
        .init_gizmo_group::<GridGizmoGroup>()
        .init_resource::<RunData>()
        .init_resource::<SelectedShip>()
        .init_resource::<TitleMenuState>()
        .init_resource::<GameAssets>()
        .init_resource::<GameFonts>()
        .init_resource::<UpgradeIcons>()
        .init_resource::<LevelUpSelection>()
        .init_resource::<SoundBank>()
        .init_resource::<SfxRateLimiter>()
        .add_event::<SfxEvent>()
        .add_event::<StartNewRunEvent>()
        .add_event::<ReturnToTitleEvent>()
        .add_event::<SelectUpgradeEvent>()
        .add_event::<SpawnExplosionEvent>()
        .add_systems(Startup, setup_camera_and_lighting)
        // Title State (SPEC.md Synthwave 3D Horizon Main Menu + Right-Side Ship Carousel)
        .add_systems(
            OnEnter(GameState::Title),
            (spawn_title_screen, spawn_title_scene),
        )
        .add_systems(
            OnExit(GameState::Title),
            (despawn_ui_root::<TitleScreenRoot>, cleanup_title_scene),
        )
        .add_systems(
            Update,
            (
                sync_title_ui_scale,
                title_screen_input,
                animate_title_scene,
            )
                .run_if(in_state(GameState::Title)),
        )
        // 3D Ship Gallery Showroom State
        .add_systems(
            OnEnter(GameState::ShipGallery),
            (spawn_ship_gallery_ui, spawn_ship_gallery_models),
        )
        .add_systems(
            OnExit(GameState::ShipGallery),
            (
                despawn_ui_root::<ShipGalleryRoot>,
                despawn_ship_gallery_models,
            ),
        )
        .add_systems(
            Update,
            (ship_gallery_input, animate_ship_gallery_models)
                .run_if(in_state(GameState::ShipGallery)),
        )
        // Playing State
        .add_systems(OnEnter(GameState::Playing), ensure_hud_spawned)
        .add_systems(
            Update,
            (
                playing_pause_toggle,
                cycle_player_ship_in_game,
                player_movement_and_dash,
                update_dash_ghosts,
                wave_director_system,
                spawn_rare_map_pickups,
                update_enemies_system,
                update_enemy_projectiles,
                weapon_firing_system,
                update_orbit_blades,
                update_player_projectiles,
                update_weapon_effects,
                cleanup_dead_enemies,
                update_pickups_system,
                check_player_death,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        // LevelUp State
        .add_systems(OnEnter(GameState::LevelUp), spawn_level_up_ui)
        .add_systems(OnExit(GameState::LevelUp), despawn_ui_root::<LevelUpRoot>)
        .add_systems(
            Update,
            (level_up_input, apply_upgrade_system).run_if(in_state(GameState::LevelUp)),
        )
        // Paused State
        .add_systems(OnEnter(GameState::Paused), spawn_pause_ui)
        .add_systems(OnExit(GameState::Paused), despawn_ui_root::<PauseRoot>)
        .add_systems(Update, pause_input.run_if(in_state(GameState::Paused)))
        // GameOver State
        .add_systems(OnEnter(GameState::GameOver), spawn_game_over_ui)
        .add_systems(OnExit(GameState::GameOver), despawn_ui_root::<GameOverRoot>)
        .add_systems(Update, game_over_input.run_if(in_state(GameState::GameOver)))
        // Always-active visual, audio, HUD, and run-start systems
        .add_systems(
            Update,
            (
                handle_start_new_run,
                handle_return_to_title,
                animate_player_halo_rings,
                update_camera_and_floor,
                draw_neon_grid_and_rings,
                spawn_explosions_system,
                update_particles_and_rings,
                play_sfx_system,
                update_hud_system.run_if(
                    in_state(GameState::Playing)
                        .or(in_state(GameState::LevelUp))
                        .or(in_state(GameState::Paused))
                        .or(in_state(GameState::GameOver)),
                ),
            ),
        )
        .run();
}

/// Resets world entities and begins a fresh Neon Survivor run.
fn handle_start_new_run(
    mut commands: Commands,
    mut events: EventReader<StartNewRunEvent>,
    mut run: ResMut<RunData>,
    selected_ship: Res<SelectedShip>,
    assets: Res<GameAssets>,
    mut next_state: ResMut<NextState<GameState>>,
    run_entities_q: Query<Entity, With<RunEntity>>,
    mut cam_q: Query<&mut Transform, With<MainCamera>>,
) {
    if events.is_empty() {
        return;
    }
    events.clear();

    for ent in run_entities_q.iter() {
        commands.entity(ent).despawn_recursive();
    }

    run.reset_for_new_run();
    spawn_player(&mut commands, &assets, selected_ship.kind);

    // Spawn a small starter pack around the arena edge so action starts immediately!
    for i in 0..5 {
        let a = (i as f32 / 5.0) * TAU;
        let pos = Vec2::new(a.cos(), a.sin()) * 19.0;
        spawn_enemy(&mut commands, &assets, EnemyKind::SwarmCube, pos, 1.0);
    }

    if let Ok(mut cam_tf) = cam_q.get_single_mut() {
        cam_tf.translation = Vec3::new(0.0, CAMERA_HEIGHT, CAMERA_Z_OFFSET);
        cam_tf.look_at(Vec3::ZERO, Vec3::NEG_Z);
    }

    next_state.set(GameState::Playing);
}

/// Cleanly exits a run back to the Title Screen showcase.
fn handle_return_to_title(
    mut commands: Commands,
    mut events: EventReader<ReturnToTitleEvent>,
    mut next_state: ResMut<NextState<GameState>>,
    run_entities_q: Query<Entity, With<RunEntity>>,
    hud_q: Query<Entity, With<HudRoot>>,
) {
    if events.is_empty() {
        return;
    }
    events.clear();

    for ent in run_entities_q.iter() {
        commands.entity(ent).despawn_recursive();
    }
    for ent in hud_q.iter() {
        commands.entity(ent).despawn_recursive();
    }

    next_state.set(GameState::Title);
}

/// Spawns all 8 player hull shapes in a crisp 4x2 live 3D showroom formation.
fn spawn_ship_gallery_models(mut commands: Commands, assets: Res<GameAssets>) {
    for (idx, &kind) in PlayerShipKind::ALL.iter().enumerate() {
        let p = gallery_slot_pos(idx);
        let (solid_mesh, edge_mesh) = assets.player_ship_meshes(kind);
        commands
            .spawn((
                GalleryShowcaseShip { kind, index: idx },
                Mesh3d(solid_mesh),
                MeshMaterial3d(assets.mat_player_core.clone()),
                Transform::from_xyz(p.x, 1.5, p.y).with_scale(Vec3::splat(1.38)),
                PointLight {
                    color: Color::srgb(0.12, 0.92, 1.0),
                    intensity: 70_000.0,
                    range: 14.0,
                    shadows_enabled: false,
                    ..default()
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(edge_mesh),
                    MeshMaterial3d(assets.mat_edge_player.clone()),
                ));
                if kind == PlayerShipKind::HaloedSpear {
                    spawn_player_halo_child(parent, &assets);
                }
            });
    }
}

fn animate_ship_gallery_models(
    time: Res<Time>,
    selected_ship: Res<SelectedShip>,
    mut q: Query<(&mut Transform, &GalleryShowcaseShip)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let blend = 1.0 - (-10.0 * dt).exp();

    for (mut tf, ship) in q.iter_mut() {
        let is_selected = selected_ship.kind == ship.kind;
        let target_scale = if is_selected { 1.75 } else { 1.32 };
        let cur_s = tf.scale.x;
        tf.scale = Vec3::splat(cur_s + (target_scale - cur_s) * blend);

        let base_y = if is_selected { 2.05 } else { 1.45 };
        let target_y = base_y + (t * 2.5 + ship.index as f32 * 0.7).sin() * 0.14;
        tf.translation.y += (target_y - tf.translation.y) * blend;

        // Angled top-down showcase yaw + continuous barrel-roll; selected ship slowly turntables
        let yaw = if is_selected {
            -0.55 + (t * 0.75).sin() * 0.65
        } else {
            -0.55
        };
        let roll = if is_selected {
            t * 1.9
        } else {
            t * 1.25 + ship.index as f32 * 0.6
        };
        tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll);
    }
}

fn despawn_ship_gallery_models(
    mut commands: Commands,
    q: Query<Entity, With<GalleryShowcaseShip>>,
) {
    for ent in q.iter() {
        commands.entity(ent).despawn_recursive();
    }
}

