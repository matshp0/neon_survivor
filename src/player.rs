use bevy::prelude::*;

use crate::components::*;
use crate::meshes::GameAssets;

pub fn spawn_player_halo_child(parent: &mut ChildBuilder, assets: &GameAssets) {
    parent.spawn((
        PlayerHaloRing { speed: -5.4 },
        Mesh3d(assets.player_halo_ring.clone()),
        MeshMaterial3d(assets.mat_edge_player.clone()),
        Transform::from_xyz(0.0, 0.0, 0.14)
            .with_rotation(Quat::from_rotation_x(0.45) * Quat::from_rotation_y(0.28)),
    ));
}

pub fn spawn_player(commands: &mut Commands, assets: &GameAssets, ship_kind: PlayerShipKind) {
    let (solid_mesh, edge_mesh) = assets.player_ship_meshes(ship_kind);
    commands
        .spawn((
            RunEntity,
            Player::default(),
            Mesh3d(solid_mesh),
            MeshMaterial3d(assets.mat_player_core.clone()),
            Transform::from_xyz(0.0, 1.0, 0.0),
            PointLight {
                color: Color::srgb(0.1, 0.9, 1.0),
                intensity: 95_000.0,
                range: 20.0,
                shadows_enabled: false,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                PlayerEdgeChild,
                Mesh3d(edge_mesh),
                MeshMaterial3d(assets.mat_edge_player.clone()),
            ));
            if ship_kind == PlayerShipKind::HaloedSpear {
                spawn_player_halo_child(parent, assets);
            }
        });
}

/// Allows hot-swapping between all 8 player hull shapes mid-run by pressing [C].
pub fn cycle_player_ship_in_game(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<GameAssets>,
    mut selected_ship: ResMut<SelectedShip>,
    mut run: ResMut<RunData>,
    mut player_q: Query<(Entity, &mut Mesh3d), (With<Player>, Without<PlayerEdgeChild>)>,
    mut edge_q: Query<&mut Mesh3d, (With<PlayerEdgeChild>, Without<Player>)>,
    halo_q: Query<Entity, With<PlayerHaloRing>>,
) {
    if !keys.just_pressed(KeyCode::KeyC) {
        return;
    }
    let Ok((player_ent, mut solid_mesh)) = player_q.get_single_mut() else {
        return;
    };

    selected_ship.kind = selected_ship.kind.next();
    let (new_solid, new_edges) = assets.player_ship_meshes(selected_ship.kind);
    solid_mesh.0 = new_solid;

    for mut edge_mesh in edge_q.iter_mut() {
        edge_mesh.0 = new_edges.clone();
    }

    for halo_ent in halo_q.iter() {
        commands.entity(halo_ent).despawn_recursive();
    }
    if selected_ship.kind == PlayerShipKind::HaloedSpear {
        commands.entity(player_ent).with_children(|parent| {
            spawn_player_halo_child(parent, &assets);
        });
    }

    run.trigger_banner(
        format!("HULL // {}", selected_ship.kind.name()),
        Color::srgb(0.14, 0.94, 1.0),
        1.8,
    );
}

/// Counter-spins the hexagonal gyro halo on Haloed Crystal Spear ships (both in-game & gallery).
pub fn animate_player_halo_rings(
    time: Res<Time>,
    mut rings_q: Query<(&mut Transform, &PlayerHaloRing)>,
) {
    let dt = time.delta_secs();
    for (mut tf, ring) in rings_q.iter_mut() {
        tf.rotate_local_z(ring.speed * dt);
    }
}

pub fn player_movement_and_dash(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    assets: Res<GameAssets>,
    selected_ship: Res<SelectedShip>,
    mut sfx: EventWriter<SfxEvent>,
    mut player_q: Query<(&mut Transform, &mut Player, &mut MeshMaterial3d<StandardMaterial>)>,
    enemies_q: Query<(Entity, &Transform, &Enemy), Without<Player>>,
) {
    let Ok((mut tf, mut player, mut mat)) = player_q.get_single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    // Timers
    if player.invuln_timer > 0.0 {
        player.invuln_timer = (player.invuln_timer - dt).max(0.0);
    }

    if player.hit_flash_timer > 0.0 {
        player.hit_flash_timer = (player.hit_flash_timer - dt).max(0.0);
        // Brief flash only when actually damaged (not on dash!)
        let want_flash = player.hit_flash_timer > 0.0 && ((player.hit_flash_timer * 18.0) as i32) % 2 == 0;
        let target_mat = if want_flash {
            &assets.mat_hit_flash
        } else {
            &assets.mat_player_core
        };
        if mat.0 != *target_mat {
            mat.0 = target_mat.clone();
        }
    } else if mat.0 != assets.mat_player_core {
        mat.0 = assets.mat_player_core.clone();
    }

    if player.dash_cooldown > 0.0 {
        player.dash_cooldown = (player.dash_cooldown - dt).max(0.0);
    }

    // Input direction on XZ plane
    let mut input = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        input.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        input.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        input.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        input.x += 1.0;
    }
    if input.length_squared() > 0.0 {
        input = input.normalize();
        player.facing = input;
    }

    // Trigger Neon Dash
    let dash_pressed = keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::ShiftLeft);
    if dash_pressed && player.dash_cooldown <= 0.0 && player.dash_timer <= 0.0 {
        player.dash_dir = if input.length_squared() > 0.0 {
            input
        } else {
            player.facing
        };
        player.dash_timer = 0.19;
        player.dash_cooldown = player.dash_max_cooldown;
        player.invuln_timer = player.invuln_timer.max(0.34);
        sfx.send(SfxEvent::Dash);
    }

    let move_vec = if player.dash_timer > 0.0 {
        player.dash_timer = (player.dash_timer - dt).max(0.0);
        // Leave glowing afterimage ghost matching the active hull
        let (ghost_mesh, _) = assets.player_ship_meshes(selected_ship.kind);
        commands.spawn((
            RunEntity,
            DashGhost {
                lifetime: 0.22,
                max_lifetime: 0.22,
            },
            Mesh3d(ghost_mesh),
            MeshMaterial3d(assets.mat_dash_ghost.clone()),
            Transform::from_translation(tf.translation)
                .with_rotation(tf.rotation)
                .with_scale(Vec3::splat(0.95)),
        ));
        player.dash_dir * (player.move_speed * 3.15)
    } else {
        input * player.move_speed
    };

    tf.translation.x += move_vec.x * dt;
    tf.translation.z += move_vec.y * dt;
    // Gentle hover bob
    tf.translation.y = 1.05 + (time.elapsed_secs() * 4.5).sin() * 0.12;

    // Sticky target lock toward the closest live enemy (matching weapon targeting), falling back
    // to movement facing. Hysteresis prevents jitter when multiple enemies are equidistant (e.g. spawn ring).
    let p_pos = Vec2::new(tf.translation.x, tf.translation.z);
    let forward = Vec2::new(-player.yaw.sin(), -player.yaw.cos());

    let live_enemies: Vec<(Entity, Vec2, f32)> = enemies_q
        .iter()
        .filter(|(_, _, e)| e.hp > 0.0)
        .map(|(ent, etf, _)| {
            let pos = Vec2::new(etf.translation.x, etf.translation.z);
            (ent, pos, pos.distance(p_pos))
        })
        .collect();

    let current_target = player
        .target_enemy
        .and_then(|ent| live_enemies.iter().copied().find(|(e, _, _)| *e == ent));

    let min_dist = live_enemies
        .iter()
        .map(|(_, _, d)| *d)
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let locked = match (current_target, min_dist) {
        (Some((cur_e, cur_pos, cur_dist)), Some(best_dist)) => {
            let switch_dist = (cur_dist - 1.5).max(cur_dist * 0.78);
            if best_dist < switch_dist {
                pick_best_target(&live_enemies, best_dist, p_pos, forward)
                    .map(|(e, pos, _)| (e, pos))
                    .or(Some((cur_e, cur_pos)))
            } else {
                Some((cur_e, cur_pos))
            }
        }
        (None, Some(best_dist)) => {
            pick_best_target(&live_enemies, best_dist, p_pos, forward).map(|(e, pos, _)| (e, pos))
        }
        _ => None,
    };

    player.target_enemy = locked.map(|(e, _)| e);

    let aim_dir = locked
        .map(|(_, pos)| (pos - p_pos).normalize_or_zero())
        .filter(|v| v.length_squared() > 0.01)
        .unwrap_or(player.facing);

    // Smooth yaw orientation toward aim target + continuous barrel-roll spin
    let target_yaw = (-aim_dir.x).atan2(-aim_dir.y);
    let mut delta_yaw = (target_yaw - player.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    delta_yaw *= 1.0 - (-22.0 * dt).exp();
    player.yaw += delta_yaw;

    let spin_speed = if player.dash_timer > 0.0 { 13.0 } else { 3.6 };
    player.roll = (player.roll + spin_speed * dt) % std::f32::consts::TAU;

    tf.rotation = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_z(player.roll);
}

fn pick_best_target(
    candidates: &[(Entity, Vec2, f32)],
    min_dist: f32,
    p_pos: Vec2,
    forward: Vec2,
) -> Option<(Entity, Vec2, f32)> {
    let tie_eps = (min_dist * 0.1).min(0.35);
    candidates
        .iter()
        .copied()
        .filter(|(_, _, d)| *d <= min_dist + tie_eps)
        .max_by(|a, b| {
            let dot_a = (a.1 - p_pos).normalize_or_zero().dot(forward);
            let dot_b = (b.1 - p_pos).normalize_or_zero().dot(forward);
            dot_a
                .partial_cmp(&dot_b)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.0.cmp(&a.0))
        })
}

pub fn update_dash_ghosts(
    mut commands: Commands,
    time: Res<Time>,
    mut ghosts_q: Query<(Entity, &mut Transform, &mut DashGhost)>,
) {
    let dt = time.delta_secs();
    for (entity, mut tf, mut ghost) in ghosts_q.iter_mut() {
        ghost.lifetime -= dt;
        if ghost.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            let frac = ghost.lifetime / ghost.max_lifetime;
            tf.scale = Vec3::splat(0.95 * frac);
        }
    }
}

pub fn check_player_death(
    mut run: ResMut<RunData>,
    mut next_state: ResMut<NextState<GameState>>,
    mut explosion_ev: EventWriter<SpawnExplosionEvent>,
    player_q: Query<(&Transform, &Player)>,
) {
    let Ok((tf, player)) = player_q.get_single() else {
        return;
    };
    if player.hp <= 0.0 {
        if run.elapsed > run.best_time {
            run.best_time = run.elapsed;
        }
        if run.kills > run.best_kills {
            run.best_kills = run.kills;
        }
        if run.level > run.best_level {
            run.best_level = run.level;
        }
        if run.bosses_defeated > run.best_bosses {
            run.best_bosses = run.bosses_defeated;
        }
        run.screen_shake = 1.2;
        explosion_ev.send(SpawnExplosionEvent {
            pos: tf.translation,
            color_idx: 0,
            count: 28,
            speed: 14.0,
            scale: 1.4,
        });
        next_state.set(GameState::GameOver);
    }
}
