use std::f32::consts::TAU;
use bevy::prelude::*;
use rand::Rng;

use crate::components::*;
use crate::meshes::GameAssets;
use crate::weapons::generate_upgrade_choices;

pub fn spawn_pickup(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: PickupKind,
    pos: Vec2,
) {
    let mut rng = rand::thread_rng();
    let bob_phase = rng.gen_range(0.0..TAU);

    match kind {
        PickupKind::XpSmall | PickupKind::XpMedium | PickupKind::XpLarge => {
            let value = match kind {
                PickupKind::XpSmall => 2.0,
                PickupKind::XpMedium => 5.5,
                PickupKind::XpLarge => 14.0,
                _ => 2.0,
            };
            commands
                .spawn((
                    RunEntity,
                    Pickup {
                        kind,
                        value,
                        magnetized: false,
                        bob_phase,
                        age: 0.0,
                    },
                    Mesh3d(assets.octahedron.clone()),
                    MeshMaterial3d(assets.mat_xp_orb.clone()),
                    Transform::from_xyz(pos.x, 0.58, pos.y).with_scale(Vec3::splat(0.42)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Mesh3d(assets.edges_octahedron.clone()),
                        MeshMaterial3d(assets.mat_edge_xp_orb.clone()),
                    ));
                });
        }
        PickupKind::HealthCross => {
            commands
                .spawn((
                    RunEntity,
                    Pickup {
                        kind,
                        value: 35.0,
                        magnetized: false,
                        bob_phase,
                        age: 0.0,
                    },
                    Mesh3d(assets.cross_3d.clone()),
                    MeshMaterial3d(assets.mat_pickup_health.clone()),
                    Transform::from_xyz(pos.x, 0.85, pos.y).with_scale(Vec3::splat(0.95)),
                    PointLight {
                        color: Color::srgb(0.20, 1.0, 0.48),
                        intensity: 60_000.0,
                        range: 11.0,
                        shadows_enabled: false,
                        ..default()
                    },
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Mesh3d(assets.edges_cross_3d.clone()),
                        MeshMaterial3d(assets.mat_edge_health.clone()),
                    ));
                });
        }
        PickupKind::MagnetOrb => {
            commands
                .spawn((
                    RunEntity,
                    Pickup {
                        kind,
                        value: 1.0,
                        magnetized: false,
                        bob_phase,
                        age: 0.0,
                    },
                    Mesh3d(assets.torus.clone()),
                    MeshMaterial3d(assets.mat_pickup_magnet.clone()),
                    Transform::from_xyz(pos.x, 0.9, pos.y).with_scale(Vec3::splat(0.75)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Mesh3d(assets.edges_torus.clone()),
                        MeshMaterial3d(assets.mat_edge_magnet.clone()),
                    ));
                    parent.spawn((
                        Mesh3d(assets.sphere.clone()),
                        MeshMaterial3d(assets.mat_edge_player.clone()),
                        Transform::from_scale(Vec3::splat(0.45)),
                    ));
                });
        }
        PickupKind::NovaBomb => {
            commands
                .spawn((
                    RunEntity,
                    Pickup {
                        kind,
                        value: 1.0,
                        magnetized: false,
                        bob_phase,
                        age: 0.0,
                    },
                    Mesh3d(assets.star_poly.clone()),
                    MeshMaterial3d(assets.mat_pickup_bomb.clone()),
                    Transform::from_xyz(pos.x, 0.9, pos.y).with_scale(Vec3::splat(0.95)),
                    PointLight {
                        color: Color::srgb(1.0, 0.28, 0.92),
                        intensity: 65_000.0,
                        range: 12.0,
                        shadows_enabled: false,
                        ..default()
                    },
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Mesh3d(assets.edges_star_poly.clone()),
                        MeshMaterial3d(assets.mat_edge_bomb.clone()),
                    ));
                });
        }
    }
}

/// Rarely spawns HealthCross (heal) and NovaBomb (screen-clear bomb) out on the arena map
/// to be discovered while exploring, rather than dropping from enemies.
pub fn spawn_rare_map_pickups(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<RunData>,
    assets: Res<GameAssets>,
    player_q: Query<&Transform, With<Player>>,
    pickups_q: Query<(Entity, &Transform, &Pickup)>,
) {
    let Ok(p_tf) = player_q.get_single() else {
        return;
    };
    let dt = time.delta_secs();
    let p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);

    let mut active_heals = 0usize;
    let mut active_bombs = 0usize;
    for (ent, tf, pickup) in pickups_q.iter() {
        if !matches!(pickup.kind, PickupKind::HealthCross | PickupKind::NovaBomb) {
            continue;
        }
        let dist = Vec2::new(tf.translation.x, tf.translation.z).distance(p_pos);
        if dist > 72.0 && pickup.age > 45.0 {
            commands.entity(ent).despawn_recursive();
            continue;
        }
        match pickup.kind {
            PickupKind::HealthCross => active_heals += 1,
            PickupKind::NovaBomb => active_bombs += 1,
            _ => {}
        }
    }

    if (active_heals + active_bombs) < 2 {
        run.map_pickup_timer -= dt;
        if run.map_pickup_timer <= 0.0 {
            let mut rng = rand::thread_rng();
            run.map_pickup_timer = rng.gen_range(38.0..56.0);
            let angle = rng.gen_range(0.0..TAU);
            let dist = rng.gen_range(26.0..38.0);
            let pos = p_pos + Vec2::new(angle.cos(), angle.sin()) * dist;

            // NovaBombs are extra rare (at most 1 on map at a time)
            let kind = if active_bombs == 0 && rng.gen_bool(0.36) {
                PickupKind::NovaBomb
            } else {
                PickupKind::HealthCross
            };
            spawn_pickup(&mut commands, &assets, kind, pos);
        }
    }
}

pub fn update_pickups_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut run: ResMut<RunData>,
    mut next_state: ResMut<NextState<GameState>>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosion_ev: EventWriter<SpawnExplosionEvent>,
    mut player_q: Query<(&Transform, &mut Player), (Without<Pickup>, Without<Enemy>)>,
    mut pickups_q: Query<(Entity, &mut Transform, &mut Pickup), Without<Enemy>>,
    mut enemies_q: Query<(&Transform, &mut Enemy, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let Ok((p_tf, mut player)) = player_q.get_single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);

    if run.xp_combo_timer > 0.0 {
        run.xp_combo_timer -= dt;
        if run.xp_combo_timer <= 0.0 {
            run.xp_combo = 0;
        }
    }

    let mut trigger_magnet_all = false;
    let mut trigger_nova_bomb = false;

    for (ent, mut tf, mut pickup) in pickups_q.iter_mut() {
        pickup.age += dt;
        let pos = Vec2::new(tf.translation.x, tf.translation.z);
        let to_player = p_pos - pos;
        let dist = to_player.length();

        // Despawn super-old far-away small XP gems to keep entity count tidy
        if dist > 55.0 && pickup.age > 25.0 && pickup.kind == PickupKind::XpSmall {
            commands.entity(ent).despawn_recursive();
            continue;
        }

        // Bob & spin
        tf.rotate_y(dt * 3.0);
        if matches!(pickup.kind, PickupKind::MagnetOrb | PickupKind::NovaBomb) {
            tf.rotate_x(dt * 2.0);
        }
        tf.translation.y = 0.65 + (pickup.age * 4.0 + pickup.bob_phase).sin() * 0.16;

        // Magnetic pull
        if dist < player.pickup_radius {
            pickup.magnetized = true;
        }

        if pickup.magnetized {
            let pull_speed = 20.0 + (1.0 / (dist + 0.35)) * 10.0;
            let step = to_player.normalize_or_zero() * pull_speed * dt;
            tf.translation.x += step.x;
            tf.translation.z += step.y;
        }

        // Collect!
        if dist < 1.05 {
            match pickup.kind {
                PickupKind::XpSmall | PickupKind::XpMedium | PickupKind::XpLarge => {
                    run.xp += pickup.value;
                    run.xp_combo = (run.xp_combo + 1).min(24);
                    run.xp_combo_timer = 1.2;
                    sfx.send(SfxEvent::XpPickup { combo: run.xp_combo });
                }
                PickupKind::HealthCross => {
                    player.hp = (player.hp + pickup.value).min(player.max_hp);
                    sfx.send(SfxEvent::PickupSpecial);
                    explosion_ev.send(SpawnExplosionEvent {
                        pos: p_tf.translation,
                        color_idx: 5,
                        count: 10,
                        speed: 7.0,
                        scale: 0.7,
                    });
                    run.trigger_banner("+35 NANO REPAIR", Color::srgb(0.2, 1.0, 0.5), 1.8);
                }
                PickupKind::MagnetOrb => {
                    trigger_magnet_all = true;
                    sfx.send(SfxEvent::PickupSpecial);
                    run.trigger_banner("HYPER MAGNET ACTIVATED!", Color::srgb(0.2, 0.75, 1.0), 2.2);
                }
                PickupKind::NovaBomb => {
                    trigger_nova_bomb = true;
                    sfx.send(SfxEvent::NovaBoom);
                    run.screen_shake = 1.0;
                    run.trigger_banner("NOVA DETONATION!", Color::srgb(1.0, 0.25, 0.9), 2.2);
                }
            }
            commands.entity(ent).despawn_recursive();
        }
    }

    if trigger_magnet_all {
        for (_, _, mut pickup) in pickups_q.iter_mut() {
            if matches!(
                pickup.kind,
                PickupKind::XpSmall | PickupKind::XpMedium | PickupKind::XpLarge
            ) {
                pickup.magnetized = true;
            }
        }
        commands.spawn((
            RunEntity,
            ShockRingVisual {
                start_radius: 1.0,
                end_radius: 26.0,
                lifetime: 0.45,
                max_lifetime: 0.45,
            },
            Mesh3d(assets.thin_torus.clone()),
            MeshMaterial3d(assets.mat_pickup_magnet.clone()),
            Transform::from_xyz(p_pos.x, 0.5, p_pos.y).with_scale(Vec3::splat(1.0)),
        ));
    }

    if trigger_nova_bomb {
        // Brief breather after clearing the screen with a Nova Bomb without starving the action
        run.spawn_accumulator = 0.0;
        run.spawn_breather_timer = run.spawn_breather_timer.max(2.0);
        run.surge_timer = run.surge_timer.max(5.0);

        commands.spawn((
            RunEntity,
            ShockRingVisual {
                start_radius: 1.0,
                end_radius: 38.0,
                lifetime: 0.48,
                max_lifetime: 0.48,
            },
            Mesh3d(assets.thin_torus.clone()),
            MeshMaterial3d(assets.mat_pickup_bomb.clone()),
            Transform::from_xyz(p_pos.x, 0.6, p_pos.y).with_scale(Vec3::splat(1.0)),
        ));

        for (_e_tf, mut enemy, mut mat) in enemies_q.iter_mut() {
            let dmg = if enemy.kind.is_boss() {
                (enemy.max_hp * 0.18).max(260.0)
            } else {
                enemy.max_hp + 9999.0
            };
            enemy.hp -= dmg;
            enemy.hit_flash = 0.12;
            *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
        }
    }

    // Check Level Up!
    if run.xp >= run.xp_to_next {
        run.xp -= run.xp_to_next;
        run.level += 1;
        run.xp_to_next = (12.0 + run.level as f32 * 9.0 + (run.level as f32).powf(1.45) * 1.8).round();
        run.upgrade_choices = generate_upgrade_choices(&player);
        sfx.send(SfxEvent::LevelUp);
        next_state.set(GameState::LevelUp);
    }
}

pub fn spawn_explosions_system(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut events: EventReader<SpawnExplosionEvent>,
) {
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        let mat = assets
            .mat_particles
            .get(ev.color_idx)
            .cloned()
            .unwrap_or_else(|| assets.mat_particles[0].clone());

        for _ in 0..ev.count {
            let angle = rng.gen_range(0.0..TAU);
            let spd = rng.gen_range(ev.speed * 0.35..ev.speed);
            let vy = rng.gen_range(2.5..7.5);
            let life = rng.gen_range(0.28..0.62);
            let scale = rng.gen_range(0.55..1.15) * ev.scale;
            commands.spawn((
                RunEntity,
                Particle {
                    velocity: Vec3::new(angle.cos() * spd, vy, angle.sin() * spd),
                    lifetime: life,
                    max_lifetime: life,
                    initial_scale: scale,
                    spin: Vec3::new(
                        rng.gen_range(-10.0..10.0),
                        rng.gen_range(-10.0..10.0),
                        rng.gen_range(-10.0..10.0),
                    ),
                    gravity: 19.0,
                },
                Mesh3d(assets.mini_shard.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(ev.pos).with_scale(Vec3::splat(scale)),
            ));
        }
    }
}

pub fn update_particles_and_rings(
    mut commands: Commands,
    time: Res<Time>,
    mut particles_q: Query<(Entity, &mut Transform, &mut Particle), Without<ShockRingVisual>>,
    mut rings_q: Query<(Entity, &mut Transform, &mut ShockRingVisual)>,
) {
    let dt = time.delta_secs();

    for (ent, mut tf, mut p) in particles_q.iter_mut() {
        p.lifetime -= dt;
        if p.lifetime <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        p.velocity.y -= p.gravity * dt;
        tf.translation += p.velocity * dt;
        if tf.translation.y < 0.12 {
            tf.translation.y = 0.12;
            p.velocity.y = -p.velocity.y * 0.42;
            p.velocity.x *= 0.8;
            p.velocity.z *= 0.8;
        }
        tf.rotate_x(p.spin.x * dt);
        tf.rotate_y(p.spin.y * dt);
        tf.rotate_z(p.spin.z * dt);
        let frac = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
        tf.scale = Vec3::splat(p.initial_scale * frac);
    }

    for (ent, mut tf, mut ring) in rings_q.iter_mut() {
        ring.lifetime -= dt;
        if ring.lifetime <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        let t = 1.0 - (ring.lifetime / ring.max_lifetime).clamp(0.0, 1.0);
        let r = ring.start_radius + (ring.end_radius - ring.start_radius) * t;
        tf.scale = Vec3::new(r, 0.35 * (1.0 - t) + 0.05, r);
    }
}
