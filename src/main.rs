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
                present_mode: PresentMode::AutoNoVsync,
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn headless_gameplay_systems_run_without_ecs_conflicts() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(OnEnter(GameState::Title), (spawn_title_screen, spawn_title_scene))
            .add_systems(
                OnExit(GameState::Title),
                (despawn_ui_root::<TitleScreenRoot>, cleanup_title_scene),
            )
            .add_systems(OnEnter(GameState::Playing), ensure_hud_spawned)
            .add_systems(OnEnter(GameState::LevelUp), spawn_level_up_ui)
            .add_systems(OnExit(GameState::LevelUp), despawn_ui_root::<LevelUpRoot>)
            .add_systems(OnEnter(GameState::Paused), spawn_pause_ui)
            .add_systems(OnExit(GameState::Paused), despawn_ui_root::<PauseRoot>)
            .add_systems(OnEnter(GameState::GameOver), spawn_game_over_ui)
            .add_systems(OnExit(GameState::GameOver), despawn_ui_root::<GameOverRoot>)
            .add_systems(
                Update,
                (
                    handle_start_new_run,
                    handle_return_to_title,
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
                    spawn_explosions_system,
                    update_particles_and_rings,
                    apply_upgrade_system,
                    check_player_death,
                    update_hud_system,
                )
                    .chain(),
            );

        // Startup
        app.update();

        // Trigger new run
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // Give player all 6 weapons so every weapon firing & effect system executes
        {
            let mut q = app.world_mut().query::<&mut Player>();
            let mut player = q.single_mut(app.world_mut());
            for &wk in WeaponKind::ALL.iter() {
                if player.weapon_level(wk) == 0 {
                    player.weapons.push(WeaponSlot::new(wk));
                }
            }
            for slot in player.weapons.iter_mut() {
                slot.cooldown = 0.0;
            }
        }

        // Spawn one of every 3D enemy archetype to exercise all AI & collision paths
        let assets_ptr = {
            let mut world = app.world_mut();
            let mut cmd_queue = bevy::ecs::world::CommandQueue::default();
            {
                let assets = world.resource::<GameAssets>();
                let mut cmds = Commands::new(&mut cmd_queue, world);
                for (i, &kind) in [
                    EnemyKind::SwarmCube,
                    EnemyKind::DartPyramid,
                    EnemyKind::SpinnerOcta,
                    EnemyKind::TankCylinder,
                    EnemyKind::SplitterCapsule,
                    EnemyKind::ShooterTorus,
                    EnemyKind::BossWarden,
                    EnemyKind::BossLancer,
                    EnemyKind::BossHarbinger,
                    EnemyKind::BossCitadel,
                    EnemyKind::BossDreadnought,
                ]
                .iter()
                .enumerate()
                {
                    spawn_enemy(&mut cmds, assets, kind, Vec2::new(6.0 + i as f32 * 2.0, 2.0), 1.0);
                }
            }
            cmd_queue.apply(&mut world);
            true
        };
        assert!(assets_ptr);

        // Step several frames
        for _ in 0..10 {
            app.update();
        }

        // Verify boss progression ladder order and prestige cycling
        assert_eq!(EnemyKind::boss_for_spawn_index(0), (EnemyKind::BossWarden, 1));
        assert_eq!(EnemyKind::boss_for_spawn_index(1), (EnemyKind::BossLancer, 1));
        assert_eq!(EnemyKind::boss_for_spawn_index(2), (EnemyKind::BossHarbinger, 1));
        assert_eq!(EnemyKind::boss_for_spawn_index(3), (EnemyKind::BossCitadel, 1));
        assert_eq!(EnemyKind::boss_for_spawn_index(4), (EnemyKind::BossDreadnought, 1));
        assert_eq!(EnemyKind::boss_for_spawn_index(5), (EnemyKind::BossWarden, 2));

        // Verify upgrade generation & selection works cleanly
        let choices = {
            let mut q = app.world_mut().query::<&Player>();
            let player = q.single(app.world());
            generate_upgrade_choices(player)
        };
        assert_eq!(choices.len(), 3);
        app.world_mut().resource_mut::<RunData>().upgrade_choices = choices;
        app.world_mut().send_event(SelectUpgradeEvent(0));
        app.update();
    }

    #[test]
    fn all_ui_states_spawn_update_and_transition_cleanly() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(OnEnter(GameState::Title), (spawn_title_screen, spawn_title_scene))
            .add_systems(
                OnExit(GameState::Title),
                (despawn_ui_root::<TitleScreenRoot>, cleanup_title_scene),
            )
            .add_systems(
                Update,
                (sync_title_ui_scale, title_screen_input, animate_title_scene)
                    .run_if(in_state(GameState::Title)),
            )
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
            .add_systems(OnEnter(GameState::Playing), ensure_hud_spawned)
            .add_systems(OnEnter(GameState::LevelUp), spawn_level_up_ui)
            .add_systems(OnExit(GameState::LevelUp), despawn_ui_root::<LevelUpRoot>)
            .add_systems(
                Update,
                (level_up_input, apply_upgrade_system).run_if(in_state(GameState::LevelUp)),
            )
            .add_systems(OnEnter(GameState::Paused), spawn_pause_ui)
            .add_systems(OnExit(GameState::Paused), despawn_ui_root::<PauseRoot>)
            .add_systems(Update, pause_input.run_if(in_state(GameState::Paused)))
            .add_systems(OnEnter(GameState::GameOver), spawn_game_over_ui)
            .add_systems(OnExit(GameState::GameOver), despawn_ui_root::<GameOverRoot>)
            .add_systems(Update, game_over_input.run_if(in_state(GameState::GameOver)))
            .add_systems(
                Update,
                (
                    handle_start_new_run,
                    handle_return_to_title,
                    animate_player_halo_rings,
                    update_hud_system.run_if(
                        in_state(GameState::Playing)
                            .or(in_state(GameState::LevelUp))
                            .or(in_state(GameState::Paused))
                            .or(in_state(GameState::GameOver)),
                    ),
                ),
            );

        // 1. Title Screen + 3D Synthwave Scene + Right-Side Ship Model Scrolling
        app.update();
        assert_eq!(
            app.world_mut().query::<&TitleScreenRoot>().iter(app.world()).count(),
            1
        );
        assert_eq!(
            app.world_mut().query::<&TitleHeroShip>().iter(app.world()).count(),
            1
        );
        // Verify mouse-wheel scrolling cycles player models cleanly on the Main Menu
        let initial_ship = app.world().resource::<SelectedShip>().kind;
        app.world_mut().send_event(bevy::input::mouse::MouseWheel {
            unit: bevy::input::mouse::MouseScrollUnit::Line,
            x: 1.0,
            y: 0.0,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<SelectedShip>().kind,
            initial_ship.next(),
            "scrolling right on main menu should advance to the next 3D player model"
        );
        assert_eq!(
            app.world_mut()
                .query::<&TitleHeroShip>()
                .single(app.world())
                .displayed_kind,
            initial_ship.next(),
            "3D hero ship model on right side should swap to match selected model"
        );

        // 1b. Enter 3D Ship Gallery (verify all 8 hull models + 8 tabs spawn cleanly)
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::ShipGallery);
        app.update();
        app.update();
        assert_eq!(
            app.world_mut()
                .query::<&GalleryShowcaseShip>()
                .iter(app.world())
                .count(),
            8
        );
        assert_eq!(
            app.world_mut()
                .query::<&GalleryShipTab>()
                .iter(app.world())
                .count(),
            8
        );
        // Select HaloedSpear before deploying to exercise halo ring spawn & animation too
        app.world_mut().resource_mut::<SelectedShip>().kind = PlayerShipKind::HaloedSpear;
        app.update();

        // 2. Start Run -> Playing + HUD
        app.world_mut().send_event(StartNewRunEvent);
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::Playing);
        assert_eq!(
            app.world_mut().query::<&TitleScreenRoot>().iter(app.world()).count(),
            0
        );
        assert_eq!(
            app.world_mut().query::<&HudRoot>().iter(app.world()).count(),
            1
        );

        // 3. Level-Up Modal (with 3 upgrade cards)
        let choices = {
            let mut q = app.world_mut().query::<&Player>();
            let player = q.single(app.world());
            generate_upgrade_choices(player)
        };
        app.world_mut().resource_mut::<RunData>().upgrade_choices = choices;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::LevelUp);
        app.update();
        app.update();
        assert_eq!(
            app.world_mut().query::<&UpgradeCardButton>().iter(app.world()).count(),
            3
        );
        app.world_mut().send_event(SelectUpgradeEvent(0));
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::Playing);
        assert_eq!(
            app.world_mut().query::<&LevelUpRoot>().iter(app.world()).count(),
            0
        );

        // 4. Pause Overlay
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::Paused);
        app.update();
        app.update();
        assert_eq!(
            app.world_mut().query::<&PauseRoot>().iter(app.world()).count(),
            1
        );

        // 5. Game Over Screen
        app.world_mut().resource_mut::<RunData>().elapsed = 42.0;
        app.world_mut().resource_mut::<RunData>().best_time = 42.0;
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::GameOver);
        app.update();
        app.update();
        assert_eq!(
            app.world_mut().query::<&GameOverRoot>().iter(app.world()).count(),
            1
        );

        // 6. Return to Title cleans up HUD & RunEntities
        app.world_mut().send_event(ReturnToTitleEvent);
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::Title);
        assert_eq!(
            app.world_mut().query::<&HudRoot>().iter(app.world()).count(),
            0
        );
        assert_eq!(
            app.world_mut().query::<&TitleScreenRoot>().iter(app.world()).count(),
            1
        );
    }

    #[test]
    fn spawn_ring_target_lock_does_not_oscillate() {
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(
                Update,
                (
                    handle_start_new_run,
                    handle_return_to_title,
                    player_movement_and_dash,
                    update_enemies_system,
                    weapon_firing_system,
                    update_player_projectiles,
                    cleanup_dead_enemies,
                )
                    .chain(),
            );

        app.update();
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // Advance with a fixed 1/60s step so the 5 equidistant starter cubes actually approach
        // and take the first PulseBolt hit + knockback without dying yet.
        let mut initial_target: Option<Entity> = None;
        for _ in 0..75 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(1.0 / 60.0));
            app.update();

            let target = app
                .world_mut()
                .query::<&Player>()
                .single(app.world())
                .target_enemy;
            assert!(target.is_some(), "player should lock onto a starter cube");

            if let Some(first) = initial_target {
                let still_alive = app
                    .world()
                    .get::<Enemy>(first)
                    .is_some_and(|e| e.hp > 0.0);
                if still_alive {
                    assert_eq!(
                        target,
                        Some(first),
                        "player focus oscillated away from live starter cube"
                    );
                } else {
                    break;
                }
            } else {
                initial_target = target;
            }
        }
    }

    #[test]
    fn xp_orbs_unified_and_rare_pickups_map_only() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.1)))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(
                Update,
                (
                    handle_start_new_run,
                    spawn_rare_map_pickups,
                    cleanup_dead_enemies,
                )
                    .chain(),
            );

        app.update();
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // 1. Spawn all three XP orb tiers and verify identical green appearance (mesh, material, scale)
        let (expected_mesh, expected_mat) = {
            let assets = app.world().resource::<GameAssets>();
            (assets.octahedron.clone(), assets.mat_xp_orb.clone())
        };
        {
            let world = app.world_mut();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            {
                let assets = world.resource::<GameAssets>();
                let mut cmds = Commands::new(&mut queue, world);
                spawn_pickup(&mut cmds, assets, PickupKind::XpSmall, Vec2::new(3.0, 0.0));
                spawn_pickup(&mut cmds, assets, PickupKind::XpMedium, Vec2::new(6.0, 0.0));
                spawn_pickup(&mut cmds, assets, PickupKind::XpLarge, Vec2::new(9.0, 0.0));
            }
            queue.apply(world);
        }
        {
            let mut q = app.world_mut().query::<(&Pickup, &Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform)>();
            let orbs: Vec<_> = q
                .iter(app.world())
                .filter(|(p, _, _, _)| matches!(p.kind, PickupKind::XpSmall | PickupKind::XpMedium | PickupKind::XpLarge))
                .collect();
            assert_eq!(orbs.len(), 3);
            for (_, mesh, mat, tf) in orbs {
                assert_eq!(mesh.0, expected_mesh);
                assert_eq!(mat.0, expected_mat);
                assert!((tf.scale - Vec3::splat(0.42)).length() < 1e-4);
            }
        }

        // 2. Kill many enemies (including bosses) and verify none ever drop HealthCross or NovaBomb
        {
            let world = app.world_mut();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            {
                let assets = world.resource::<GameAssets>();
                let mut cmds = Commands::new(&mut queue, world);
                for i in 0..80 {
                    let kind = if i % 16 == 0 {
                        EnemyKind::BossWarden
                    } else if i % 16 == 8 {
                        EnemyKind::BossDreadnought
                    } else {
                        EnemyKind::SwarmCube
                    };
                    spawn_enemy(&mut cmds, assets, kind, Vec2::new(10.0 + i as f32 * 0.1, 10.0), 1.0);
                }
            }
            queue.apply(world);
            let mut eq = world.query::<&mut Enemy>();
            for mut e in eq.iter_mut(world) {
                e.hp = 0.0;
            }
        }
        // Keep rare map pickup timer high so map spawner doesn't fire during enemy cleanup check
        app.world_mut().resource_mut::<RunData>().map_pickup_timer = 999.0;
        app.update();

        {
            let mut pq = app.world_mut().query::<&Pickup>();
            let rare_drops = pq
                .iter(app.world())
                .filter(|p| matches!(p.kind, PickupKind::HealthCross | PickupKind::NovaBomb))
                .count();
            assert_eq!(rare_drops, 0, "enemies and bosses must never drop heals or nova bombs");
        }

        // 3. Expire map_pickup_timer and verify a rare HealthCross or NovaBomb spawns out on the map
        app.world_mut().resource_mut::<RunData>().map_pickup_timer = 0.05;
        app.update();

        {
            let mut pq = app.world_mut().query::<(&Pickup, &Transform)>();
            let rare_map_pickups: Vec<_> = pq
                .iter(app.world())
                .filter(|(p, _)| matches!(p.kind, PickupKind::HealthCross | PickupKind::NovaBomb))
                .collect();
            assert_eq!(rare_map_pickups.len(), 1, "expected 1 rare pickup spawned on map");
            let dist = Vec2::new(
                rare_map_pickups[0].1.translation.x,
                rare_map_pickups[0].1.translation.z,
            )
            .length();
            assert!((25.0..=39.0).contains(&dist), "rare map pickup should spawn out on the map (got dist={dist})");
        }

        // 4. Verify rare map pickup cap (max 2 active on the map at once)
        for _ in 0..3 {
            app.world_mut().resource_mut::<RunData>().map_pickup_timer = 0.05;
            app.update();
        }
        {
            let mut pq = app.world_mut().query::<&Pickup>();
            let rare_count = pq
                .iter(app.world())
                .filter(|p| matches!(p.kind, PickupKind::HealthCross | PickupKind::NovaBomb))
                .count();
            assert_eq!(rare_count, 2, "rare map pickups should be capped at 2 active at once");
        }
    }

    #[test]
    fn swarms_cap_at_2_to_3_types_and_scale_with_tanky_bosses() {
        use bevy::time::TimeUpdateStrategy;
        use std::collections::HashSet;
        use std::time::Duration;

        // 1. Every wave definition across 15 minutes must strictly field 2-3 unique enemy types
        //    (including surge types and SplitterCapsule's SwarmCube children).
        for sec in (0..=900).step_by(30) {
            let (_wave_num, _cycle, wave) = wave_info_for_time(sec as f32);
            let unique: HashSet<EnemyKind> = wave.roster.iter().map(|(k, _)| *k).collect();
            assert!(
                (2..=3).contains(&unique.len()),
                "wave '{}' at {}s should have 2-3 types, found {}",
                wave.title,
                sec,
                unique.len()
            );
            assert!(wave.contains(wave.surge_primary));
            assert!(wave.contains(wave.surge_escort));
            if unique.contains(&EnemyKind::SplitterCapsule) {
                assert!(
                    unique.contains(&EnemyKind::SwarmCube),
                    "wave '{}' includes SplitterCapsule without SwarmCube in its 3-type cap",
                    wave.title
                );
            }
        }

        // 2. Scaling monotonically increases HP, boss HP, speed, damage, and max enemy cap over time
        let s0 = enemy_scaling_for_time(0.0);
        let s1 = enemy_scaling_for_time(60.0);
        let s3 = enemy_scaling_for_time(180.0);
        let s5 = enemy_scaling_for_time(300.0);
        assert!(s0.hp < s1.hp && s1.hp < s3.hp && s3.hp < s5.hp);
        assert!(s0.boss_hp < s1.boss_hp && s1.boss_hp < s3.boss_hp && s3.boss_hp < s5.boss_hp);
        assert!(s0.speed < s1.speed && s1.speed < s3.speed && s3.speed < s5.speed);
        assert!(s0.damage < s1.damage && s1.damage < s3.damage && s3.damage < s5.damage);

        let c0 = max_enemies_for_time(0.0);
        let c1 = max_enemies_for_time(60.0);
        let c3 = max_enemies_for_time(180.0);
        let c5 = max_enemies_for_time(300.0);
        let c10 = max_enemies_for_time(600.0);
        assert!(c0 < c1 && c1 < c3 && c3 < c5 && c5 <= c10 && c10 == HARD_MAX_ENEMIES);

        // 3. Simulate wave_director_system at early game (0s) and Wave 3 (62s) to verify
        //    time-scaled enemy cap enforcement, <=3 active types, and tanky boss HP.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.5)))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(Update, (handle_start_new_run, wave_director_system).chain());

        app.update();
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // Early game (0s..15s): pump spawn accumulator and verify enemy count stays within max_enemies_for_time
        for _ in 0..25 {
            app.world_mut().resource_mut::<RunData>().spawn_accumulator += 6.0;
            app.update();
            let elapsed = app.world().resource::<RunData>().elapsed;
            let cap = max_enemies_for_time(elapsed);
            let non_boss_count = app
                .world_mut()
                .query::<&Enemy>()
                .iter(app.world())
                .filter(|e| !e.kind.is_boss())
                .count();
            assert!(
                non_boss_count <= cap,
                "active non-boss enemies ({non_boss_count}) exceeded time-scaled cap ({cap}) at t={elapsed}s"
            );
        }

        // Clear enemies so we inspect purely Wave 3 spawns + Boss I Warden
        let starter_enemies: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<Enemy>>()
            .iter(app.world())
            .collect();
        for ent in starter_enemies {
            app.world_mut().entity_mut(ent).despawn_recursive();
        }

        assert_eq!(RunData::default().next_boss_time, 180.0);

        {
            let mut run = app.world_mut().resource_mut::<RunData>();
            run.elapsed = 180.5;
            run.next_boss_time = BOSS_SPAWN_INTERVAL_SECS;
            run.surge_timer = 0.1;
        }
        for _ in 0..8 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<RunData>().next_boss_time,
            360.0,
            "next boss timer should advance by 3 minutes (180s)"
        );

        let mut non_boss_kinds = HashSet::new();
        let mut non_boss_count = 0usize;
        let mut boss_hp = 0.0_f32;
        {
            let mut eq = app.world_mut().query::<&Enemy>();
            for enemy in eq.iter(app.world()) {
                if enemy.kind.is_boss() {
                    boss_hp = boss_hp.max(enemy.max_hp);
                } else {
                    non_boss_kinds.insert(enemy.kind);
                    non_boss_count += 1;
                }
            }
        }
        let elapsed_after = app.world().resource::<RunData>().elapsed;
        assert!(
            non_boss_count <= max_enemies_for_time(elapsed_after),
            "wave 3 non-boss count ({non_boss_count}) exceeded cap ({})",
            max_enemies_for_time(elapsed_after)
        );
        assert!(
            !non_boss_kinds.is_empty() && non_boss_kinds.len() <= 3,
            "expected at most 3 simultaneous non-boss enemy types, got {:?}",
            non_boss_kinds
        );
        assert!(
            boss_hp >= 3200.0,
            "Tier I boss should be substantially tankier (got max_hp={boss_hp})"
        );
    }

    #[test]
    fn weapons_scale_to_level_9_with_visual_evolutions_at_5_and_9() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        assert_eq!(WeaponKind::MAX_LEVEL, 9);
        assert_eq!(WeaponKind::tier_for_level(1), 0);
        assert_eq!(WeaponKind::tier_for_level(4), 0);
        assert_eq!(WeaponKind::tier_for_level(5), 1);
        assert_eq!(WeaponKind::tier_for_level(8), 1);
        assert_eq!(WeaponKind::tier_for_level(9), 2);
        assert_ne!(WeaponKind::tier_color(0), WeaponKind::tier_color(1));
        assert_ne!(WeaponKind::tier_color(1), WeaponKind::tier_color(2));
        assert_ne!(WeaponKind::tier_color(0), WeaponKind::tier_color(2));

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.05)))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(OnEnter(GameState::LevelUp), spawn_level_up_ui)
            .add_systems(OnExit(GameState::LevelUp), despawn_ui_root::<LevelUpRoot>)
            .add_systems(
                Update,
                (
                    handle_start_new_run,
                    weapon_firing_system,
                    update_orbit_blades,
                    update_player_projectiles,
                    update_weapon_effects,
                    apply_upgrade_system,
                )
                    .chain(),
            );

        app.update();
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // Equip all 6 weapons and test LV.5 Overdrive + LV.9 Apex visual & mechanical transforms
        let (pulse_mat_t1, pulse_mat_t2, orbit_mat_t1, orbit_mat_t2, nova_mat_t1, nova_mat_t2) = {
            let assets = app.world().resource::<GameAssets>();
            (
                assets.pulse_mat(1),
                assets.pulse_mat(2),
                assets.orbit_mats(1).0,
                assets.orbit_mats(2).0,
                assets.nova_mat(1),
                assets.nova_mat(2),
            )
        };

        // 1. Set all weapons to LV.4 and upgrade PulseBolt to LV.5 via SelectUpgradeEvent to test UI + banner
        {
            let mut pq = app.world_mut().query::<&mut Player>();
            let mut player = pq.single_mut(app.world_mut());
            player.weapons = WeaponKind::ALL
                .iter()
                .map(|&k| WeaponSlot {
                    kind: k,
                    level: 4,
                    cooldown: 99.0,
                })
                .collect();
        }
        app.world_mut().resource_mut::<RunData>().upgrade_choices = vec![
            UpgradeKind::Weapon(WeaponKind::PulseBolt),
            UpgradeKind::Weapon(WeaponKind::OrbitBlades),
            UpgradeKind::Weapon(WeaponKind::PlasmaNova),
        ];
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::LevelUp);
        app.update();
        app.world_mut().send_event(SelectUpgradeEvent(0));
        app.update();
        assert!(
            app.world()
                .resource::<RunData>()
                .banner
                .as_ref()
                .is_some_and(|(txt, _, _)| txt.contains("OVERDRIVE EVOLVED")),
            "reaching LV.5 should trigger an Overdrive evolution banner"
        );

        // 2. Fire all 6 weapons at LV.5 (Overdrive — Hyper Violet)
        {
            let mut pq = app.world_mut().query::<&mut Player>();
            let mut player = pq.single_mut(app.world_mut());
            for slot in player.weapons.iter_mut() {
                slot.level = 5;
                slot.cooldown = 0.0;
            }
        }
        app.update();
        app.update();

        // Check LV.5 PulseBolt (5 violet bolts with splash), OrbitBlades (6 violet octahedrons), PlasmaNova (2 violet waves)
        {
            let mut proj_q = app.world_mut().query::<(&PlayerProjectile, &MeshMaterial3d<StandardMaterial>)>();
            let violet_bolts: Vec<_> = proj_q
                .iter(app.world())
                .filter(|(p, m)| !p.homing && m.0 == pulse_mat_t1)
                .collect();
            assert_eq!(violet_bolts.len(), 5, "LV.5 PulseBolt should fire 5 Hyper Violet bolts");
            assert!(violet_bolts.iter().all(|(p, _)| p.splash_radius > 0.0 && p.tier == 1));

            let mut blade_q = app.world_mut().query::<(&OrbitBlade, &MeshMaterial3d<StandardMaterial>)>();
            let blades: Vec<_> = blade_q.iter(app.world()).collect();
            assert_eq!(blades.len(), 6, "LV.5 OrbitBlades should spawn 6 violet octa-sawblades");
            assert!(blades.iter().all(|(b, m)| b.tier == 1 && m.0 == orbit_mat_t1));

            let mut nova_q = app.world_mut().query::<(&PlasmaNovaWave, &MeshMaterial3d<StandardMaterial>)>();
            let waves: Vec<_> = nova_q.iter(app.world()).collect();
            assert_eq!(waves.len(), 2, "LV.5 PlasmaNova should spawn twin violet echo shockwaves");
            assert!(waves.iter().all(|(_, m)| m.0 == nova_mat_t1));
        }

        // Clear existing projectiles/waves before testing LV.9 Apex
        let old_proj: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, Or<(With<PlayerProjectile>, With<PlasmaNovaWave>)>>()
            .iter(app.world())
            .collect();
        for ent in old_proj {
            app.world_mut().entity_mut(ent).despawn_recursive();
        }

        // 3. Upgrade PulseBolt from LV.8 -> LV.9 via SelectUpgradeEvent and fire all 6 weapons at LV.9 (Apex — Solar Gold)
        {
            let mut pq = app.world_mut().query::<&mut Player>();
            let mut player = pq.single_mut(app.world_mut());
            for slot in player.weapons.iter_mut() {
                slot.level = if slot.kind == WeaponKind::PulseBolt { 8 } else { 9 };
                slot.cooldown = 99.0;
            }
        }
        app.world_mut().resource_mut::<RunData>().upgrade_choices = vec![
            UpgradeKind::Weapon(WeaponKind::PulseBolt),
            UpgradeKind::HealBurst,
            UpgradeKind::HealBurst,
        ];
        app.world_mut().resource_mut::<NextState<GameState>>().set(GameState::LevelUp);
        app.update();
        app.world_mut().send_event(SelectUpgradeEvent(0));
        app.update();
        assert!(
            app.world()
                .resource::<RunData>()
                .banner
                .as_ref()
                .is_some_and(|(txt, _, _)| txt.contains("APEX ASCENSION")),
            "reaching LV.9 should trigger an Apex Ascension banner"
        );

        {
            let mut pq = app.world_mut().query::<&mut Player>();
            let mut player = pq.single_mut(app.world_mut());
            for slot in player.weapons.iter_mut() {
                slot.cooldown = 0.0;
            }
        }
        app.update();

        {
            let mut proj_q = app.world_mut().query::<(&PlayerProjectile, &MeshMaterial3d<StandardMaterial>)>();
            let gold_bolts: Vec<_> = proj_q
                .iter(app.world())
                .filter(|(_, m)| m.0 == pulse_mat_t2)
                .collect();
            assert_eq!(gold_bolts.len(), 11, "LV.9 PulseBolt should fire 8 front + 3 rear golden homing lances");
            assert!(gold_bolts.iter().all(|(p, _)| p.homing && p.tier == 2));

            let mut blade_q = app.world_mut().query::<(&OrbitBlade, &MeshMaterial3d<StandardMaterial>)>();
            let blades: Vec<_> = blade_q.iter(app.world()).collect();
            assert_eq!(blades.len(), 12, "LV.9 OrbitBlades should morph into 12 dual-ring Solar Gold star blades");
            assert!(blades.iter().all(|(b, m)| b.tier == 2 && m.0 == orbit_mat_t2));
            assert!(blades.iter().any(|(b, _)| b.spin_dir > 0.0) && blades.iter().any(|(b, _)| b.spin_dir < 0.0));

            let mut nova_q = app.world_mut().query::<(&PlasmaNovaWave, &MeshMaterial3d<StandardMaterial>)>();
            let waves: Vec<_> = nova_q.iter(app.world()).collect();
            assert_eq!(waves.len(), 3, "LV.9 PlasmaNova should spawn triple cascading Solar Gold supernova rings");
            assert!(waves.iter().all(|(_, m)| m.0 == nova_mat_t2));
        }
    }

    #[test]
    fn spawns_use_directional_front_and_grant_post_kill_breather() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.25)))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(
                Update,
                (
                    handle_start_new_run,
                    wave_director_system,
                    cleanup_dead_enemies,
                )
                    .chain(),
            );

        app.update();
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // Clear starter cubes so we strictly inspect wave_director_system spawns
        let starters: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<Enemy>>()
            .iter(app.world())
            .collect();
        for ent in starters {
            app.world_mut().entity_mut(ent).despawn_recursive();
        }

        // 1. Lock the active spawn front at angle 0.0 (+X) and trigger both continuous spawns and a surge
        {
            let mut run = app.world_mut().resource_mut::<RunData>();
            run.elapsed = 120.0;
            run.spawn_front_angle = 0.0;
            run.spawn_front_timer = 10.0;
            run.spawn_accumulator = 3.0;
            run.surge_timer = 0.05;
        }
        app.update();

        // Verify every spawned enemy arrived on the active front half-plane (within ±75° of front, leaving >210° clear!)
        let mut spawned_count = 0usize;
        {
            let mut eq = app.world_mut().query::<(&Transform, &Enemy)>();
            for (tf, enemy) in eq.iter(app.world()) {
                if enemy.kind.is_boss() {
                    continue;
                }
                spawned_count += 1;
                let offset = Vec2::new(tf.translation.x, tf.translation.z);
                let dist = offset.length();
                assert!(
                    dist >= 22.5,
                    "enemies should spawn outside the immediate dodge zone (got dist={dist})"
                );
                let angle = offset.y.atan2(offset.x).abs();
                assert!(
                    angle <= 1.35,
                    "spawned enemy at angle {angle:.2} rad should stay within the active directional front"
                );
            }
        }
        assert!(spawned_count >= 14, "expected healthy directional swarm + surge spawns, got {spawned_count}");

        // 2. Kill all active mobs at once and verify a brief breather triggers instead of an immediate surge flood
        {
            let mut eq = app.world_mut().query::<&mut Enemy>();
            for mut enemy in eq.iter_mut(app.world_mut()) {
                enemy.hp = 0.0;
            }
            let mut run = app.world_mut().resource_mut::<RunData>();
            run.surge_timer = 0.0;
            run.spawn_accumulator = 3.0;
        }
        app.update(); // cleanup_dead_enemies triggers the breather

        {
            let run = app.world().resource::<RunData>();
            assert!(
                run.spawn_breather_timer >= 1.0,
                "killing a large crowd should grant a brief spawn breather (got {})",
                run.spawn_breather_timer
            );
            assert!(
                run.surge_timer >= 2.5,
                "killing a large crowd should briefly delay any pending surge (got {})",
                run.surge_timer
            );
        }

        // Next frame during breather should trickle cleanly without unleashing a sudden surge flood
        app.update();
        let refilled = app
            .world_mut()
            .query::<&Enemy>()
            .iter(app.world())
            .filter(|e| !e.kind.is_boss())
            .count();
        assert!(
            refilled <= 3,
            "post-kill breather should prevent instant surge flooding (got {refilled} mobs)"
        );

        // 3. Verify TankCylinder stays killable at 3:00 while late-game (4:00-6:00+) HP & enemy cap ramp up strongly
        let scale_3m = enemy_scaling_for_time(180.0);
        let scale_5m = enemy_scaling_for_time(300.0);
        let tank_hp_3m = 92.0 * scale_3m.hp;
        assert!(
            tank_hp_3m < 400.0,
            "TankCylinder at 3:00 should be killable (got {tank_hp_3m:.1} HP)"
        );
        assert!(
            scale_5m.hp > scale_3m.hp * 2.5,
            "late-game HP scaling after 3-4m should ramp substantially (3m={}, 5m={})",
            scale_3m.hp,
            scale_5m.hp
        );
        assert!(
            max_enemies_for_time(300.0) >= 250 && max_enemies_for_time(360.0) == HARD_MAX_ENEMIES,
            "late-game enemy count cap should scale up strongly after 3-4m"
        );
        let scale_10m = enemy_scaling_for_time(600.0);
        assert!(
            5.8 * scale_10m.speed < Player::default().move_speed,
            "even fastest DartPyramid at max time scaling should stay slower than player base speed"
        );
    }

    #[test]
    fn only_bosses_fire_enemy_projectiles() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.1)))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Font>>()
            .init_resource::<Assets<AudioSource>>()
            .init_resource::<ClearColor>()
            .insert_resource({
                let mut store = GizmoConfigStore::default();
                store.insert(GizmoConfig::default(), GridGizmoGroup);
                store
            })
            .init_resource::<UiScale>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_state::<GameState>()
            .init_resource::<RunData>()
            .init_resource::<SelectedShip>()
            .init_resource::<TitleMenuState>()
            .init_resource::<GameAssets>()
            .init_resource::<GameFonts>()
            .init_resource::<UpgradeIcons>()
            .init_resource::<LevelUpSelection>()
            .init_resource::<SoundBank>()
            .init_resource::<SfxRateLimiter>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_event::<SfxEvent>()
            .add_event::<StartNewRunEvent>()
            .add_event::<ReturnToTitleEvent>()
            .add_event::<SelectUpgradeEvent>()
            .add_event::<SpawnExplosionEvent>()
            .add_systems(
                Update,
                (handle_start_new_run, update_enemies_system).chain(),
            );

        app.update();
        app.world_mut().send_event(StartNewRunEvent);
        app.update();

        // Spawn every ordinary enemy archetype close to the player and force shoot_timer = 0
        {
            let world = app.world_mut();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            {
                let assets = world.resource::<GameAssets>();
                let mut cmds = Commands::new(&mut queue, world);
                for (i, &kind) in [
                    EnemyKind::SwarmCube,
                    EnemyKind::DartPyramid,
                    EnemyKind::SpinnerOcta,
                    EnemyKind::TankCylinder,
                    EnemyKind::SplitterCapsule,
                    EnemyKind::ShooterTorus,
                ]
                .iter()
                .enumerate()
                {
                    spawn_enemy(&mut cmds, assets, kind, Vec2::new(8.0 + i as f32, 0.0), 1.0);
                }
            }
            queue.apply(world);
            let mut eq = world.query::<&mut Enemy>();
            for mut enemy in eq.iter_mut(world) {
                enemy.shoot_timer = 0.0;
            }
        }
        for _ in 0..5 {
            app.update();
        }
        let ordinary_bullets = app
            .world_mut()
            .query::<&EnemyProjectile>()
            .iter(app.world())
            .count();
        assert_eq!(
            ordinary_bullets, 0,
            "ordinary enemies must never spawn projectiles"
        );

        // Now spawn a boss and verify bosses still shoot projectiles
        {
            let world = app.world_mut();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            {
                let assets = world.resource::<GameAssets>();
                let mut cmds = Commands::new(&mut queue, world);
                spawn_enemy(&mut cmds, assets, EnemyKind::BossWarden, Vec2::new(10.0, 0.0), 1.0);
            }
            queue.apply(world);
            let mut eq = world.query::<&mut Enemy>();
            for mut enemy in eq.iter_mut(world) {
                if enemy.kind.is_boss() {
                    enemy.shoot_timer = 0.0;
                }
            }
        }
        app.update();
        let boss_bullets = app
            .world_mut()
            .query::<&EnemyProjectile>()
            .iter(app.world())
            .count();
        assert!(boss_bullets > 0, "bosses should still fire projectiles");
    }
}
