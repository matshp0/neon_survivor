use std::f32::consts::{FRAC_PI_2, TAU};
use bevy::prelude::*;
use rand::Rng;

use crate::components::*;
use crate::meshes::GameAssets;
use crate::pickups::spawn_pickup;

pub const HARD_MAX_ENEMIES: usize = 240;
pub const WAVE_DURATION_SECS: f32 = 90.0;

/// Maximum simultaneous non-boss enemies allowed on the map, scaling smoothly with run time.
pub fn max_enemies_for_time(elapsed: f32) -> usize {
    let m = (elapsed / 60.0).max(0.0);
    let cap = (18.0 + m * 22.0 + m * m * 3.2).round() as usize;
    cap.min(HARD_MAX_ENEMIES)
}

#[derive(Debug, Clone, Copy)]
pub struct EnemyScaling {
    pub hp: f32,
    pub boss_hp: f32,
    pub speed: f32,
    pub damage: f32,
}

/// Time-based scaling curves for enemy health, boss health, speed, and damage.
pub fn enemy_scaling_for_time(elapsed: f32) -> EnemyScaling {
    let m = (elapsed / 60.0).max(0.0);
    EnemyScaling {
        hp: 1.0 + m * 0.85 + m * m * 0.48,
        boss_hp: 1.0 + m * 1.05 + m * m * 0.50,
        speed: (1.0 + m * 0.095).min(1.58),
        damage: 1.0 + m * 0.22,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SwarmWaveDef {
    pub title: &'static str,
    pub color: Color,
    /// Strictly 2-3 complementary non-boss enemy types active simultaneously in this wave.
    pub roster: &'static [(EnemyKind, f32)],
    pub surge_primary: EnemyKind,
    pub surge_escort: EnemyKind,
}

impl SwarmWaveDef {
    pub fn contains(&self, kind: EnemyKind) -> bool {
        self.roster.iter().any(|(k, _)| *k == kind)
    }

    pub fn pick(&self, rng: &mut impl Rng) -> EnemyKind {
        let total: f32 = self.roster.iter().map(|(_, w)| *w).sum();
        let mut roll = rng.gen::<f32>() * total;
        for &(kind, weight) in self.roster {
            roll -= weight;
            if roll <= 0.0 {
                return kind;
            }
        }
        self.roster[0].0
    }
}

/// Curated 6-wave swarm rotation. Every wave fields strictly 2-3 enemy types at once
/// (including SplitterCapsule's SwarmCube children) and loops with escalating overdrive scaling.
pub const SWARM_WAVES: [SwarmWaveDef; 6] = [
    SwarmWaveDef {
        title: "NEON VANGUARD",
        color: Color::srgb(0.0, 0.95, 1.0),
        roster: &[(EnemyKind::SwarmCube, 0.65), (EnemyKind::DartPyramid, 0.35)],
        surge_primary: EnemyKind::SwarmCube,
        surge_escort: EnemyKind::DartPyramid,
    },
    SwarmWaveDef {
        title: "RAZOR WEAVE",
        color: Color::srgb(1.0, 0.62, 0.12),
        roster: &[
            (EnemyKind::DartPyramid, 0.42),
            (EnemyKind::SpinnerOcta, 0.38),
            (EnemyKind::SwarmCube, 0.20),
        ],
        surge_primary: EnemyKind::DartPyramid,
        surge_escort: EnemyKind::SpinnerOcta,
    },
    SwarmWaveDef {
        title: "IRON PHALANX",
        color: Color::srgb(1.0, 0.18, 0.32),
        roster: &[
            (EnemyKind::SpinnerOcta, 0.42),
            (EnemyKind::TankCylinder, 0.30),
            (EnemyKind::DartPyramid, 0.28),
        ],
        surge_primary: EnemyKind::SpinnerOcta,
        surge_escort: EnemyKind::TankCylinder,
    },
    SwarmWaveDef {
        title: "MITOSIS BREACH",
        color: Color::srgb(1.0, 0.88, 0.22),
        roster: &[
            (EnemyKind::SplitterCapsule, 0.46),
            (EnemyKind::SwarmCube, 0.32),
            (EnemyKind::TankCylinder, 0.22),
        ],
        surge_primary: EnemyKind::SplitterCapsule,
        surge_escort: EnemyKind::TankCylinder,
    },
    SwarmWaveDef {
        title: "CROSSFIRE SIEGE",
        color: Color::srgb(1.0, 0.38, 0.16),
        roster: &[
            (EnemyKind::ShooterTorus, 0.38),
            (EnemyKind::TankCylinder, 0.32),
            (EnemyKind::SpinnerOcta, 0.30),
        ],
        surge_primary: EnemyKind::SpinnerOcta,
        surge_escort: EnemyKind::ShooterTorus,
    },
    SwarmWaveDef {
        title: "APEX HORDE",
        color: Color::srgb(0.80, 0.30, 1.0),
        roster: &[
            (EnemyKind::SplitterCapsule, 0.42),
            (EnemyKind::ShooterTorus, 0.34),
            (EnemyKind::SwarmCube, 0.24),
        ],
        surge_primary: EnemyKind::SwarmCube,
        surge_escort: EnemyKind::SplitterCapsule,
    },
];

pub fn wave_info_for_time(elapsed: f32) -> (u32, u32, &'static SwarmWaveDef) {
    let wave_number = (elapsed.max(0.0) / WAVE_DURATION_SECS) as u32 + 1;
    let cycle = (wave_number - 1) / (SWARM_WAVES.len() as u32) + 1;
    let idx = ((wave_number - 1) as usize) % SWARM_WAVES.len();
    (wave_number, cycle, &SWARM_WAVES[idx])
}

pub fn spawn_enemy(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: EnemyKind,
    pos_xz: Vec2,
    hp_scale: f32,
) {
    spawn_enemy_scaled(commands, assets, kind, pos_xz, hp_scale, 1.0, 1.0, 1);
}

pub fn spawn_enemy_scaled(
    commands: &mut Commands,
    assets: &GameAssets,
    kind: EnemyKind,
    pos_xz: Vec2,
    hp_scale: f32,
    speed_scale: f32,
    damage_scale: f32,
    boss_cycle: u32,
) {
    let mut rng = rand::thread_rng();
    let (mesh, mat, edge_mesh, edge_mat, hp, speed, damage, radius, xp, base_scale, hover_y, spin_axis, spin_speed) =
        match kind {
            EnemyKind::SwarmCube => (
                assets.cube.clone(),
                assets.mat_enemy_cube.clone(),
                assets.edges_cube.clone(),
                assets.mat_edge_cube.clone(),
                28.0 * hp_scale,
                6.0 * speed_scale,
                12.0 * damage_scale,
                0.72,
                2.0,
                0.95,
                0.75,
                Vec3::new(0.7, 1.0, 0.4).normalize(),
                2.6,
            ),
            EnemyKind::DartPyramid => (
                assets.cone.clone(),
                assets.mat_enemy_dart.clone(),
                assets.edges_cone.clone(),
                assets.mat_edge_dart.clone(),
                20.0 * hp_scale,
                9.2 * speed_scale,
                10.5 * damage_scale,
                0.62,
                2.5,
                0.95,
                0.85,
                Vec3::Y,
                0.0,
            ),
            EnemyKind::SpinnerOcta => (
                assets.octahedron.clone(),
                assets.mat_enemy_octa.clone(),
                assets.edges_octahedron.clone(),
                assets.mat_edge_octa.clone(),
                56.0 * hp_scale,
                6.7 * speed_scale,
                14.0 * damage_scale,
                0.82,
                4.5,
                1.05,
                1.05,
                Vec3::new(0.2, 1.0, 0.15).normalize(),
                4.2,
            ),
            EnemyKind::TankCylinder => (
                assets.cylinder.clone(),
                assets.mat_enemy_tank.clone(),
                assets.edges_cylinder.clone(),
                assets.mat_edge_tank.clone(),
                195.0 * hp_scale,
                4.2 * speed_scale,
                22.0 * damage_scale,
                1.12,
                9.0,
                1.25,
                0.95,
                Vec3::Y,
                1.5,
            ),
            EnemyKind::SplitterCapsule => (
                assets.capsule.clone(),
                assets.mat_enemy_splitter.clone(),
                assets.edges_capsule.clone(),
                assets.mat_edge_splitter.clone(),
                74.0 * hp_scale,
                6.2 * speed_scale,
                13.5 * damage_scale,
                0.78,
                5.0,
                1.05,
                0.9,
                Vec3::new(1.0, 0.4, 0.6).normalize(),
                3.4,
            ),
            EnemyKind::ShooterTorus => (
                assets.torus.clone(),
                assets.mat_enemy_shooter.clone(),
                assets.edges_torus.clone(),
                assets.mat_edge_shooter.clone(),
                82.0 * hp_scale,
                5.8 * speed_scale,
                14.5 * damage_scale,
                0.9,
                7.0,
                1.0,
                1.1,
                Vec3::new(0.4, 1.0, 0.8).normalize(),
                3.0,
            ),
            EnemyKind::BossWarden => (
                assets.boss_warden.clone(),
                assets.mat_boss_warden.clone(),
                assets.edges_boss_warden.clone(),
                assets.mat_edge_boss_warden.clone(),
                1400.0 * hp_scale,
                5.2 * speed_scale,
                22.0 * damage_scale,
                1.55,
                28.0,
                1.45,
                1.35,
                Vec3::new(0.35, 1.0, 0.25).normalize(),
                1.8,
            ),
            EnemyKind::BossLancer => (
                assets.boss_lancer.clone(),
                assets.mat_boss_lancer.clone(),
                assets.edges_boss_lancer.clone(),
                assets.mat_edge_boss_lancer.clone(),
                2100.0 * hp_scale,
                6.1 * speed_scale,
                26.0 * damage_scale,
                1.75,
                40.0,
                1.65,
                1.45,
                Vec3::Y,
                0.0,
            ),
            EnemyKind::BossHarbinger => (
                assets.boss_harbinger.clone(),
                assets.mat_boss_harbinger.clone(),
                assets.edges_boss_harbinger.clone(),
                assets.mat_edge_boss_harbinger.clone(),
                3000.0 * hp_scale,
                5.0 * speed_scale,
                28.0 * damage_scale,
                1.95,
                52.0,
                1.85,
                1.65,
                Vec3::Y,
                1.9,
            ),
            EnemyKind::BossCitadel => (
                assets.boss_citadel.clone(),
                assets.mat_boss_citadel.clone(),
                assets.edges_boss_citadel.clone(),
                assets.mat_edge_boss_citadel.clone(),
                4200.0 * hp_scale,
                4.5 * speed_scale,
                32.0 * damage_scale,
                2.20,
                65.0,
                2.05,
                1.80,
                Vec3::Y,
                1.1,
            ),
            EnemyKind::BossDreadnought => (
                assets.boss_dreadnought.clone(),
                assets.mat_enemy_boss.clone(),
                assets.edges_boss_dreadnought.clone(),
                assets.mat_edge_boss.clone(),
                5800.0 * hp_scale,
                5.3 * speed_scale,
                36.0 * damage_scale,
                2.55,
                85.0,
                2.35,
                2.05,
                Vec3::new(0.28, 1.0, 0.22).normalize(),
                1.45,
            ),
        };

    let mut entity_cmd = commands.spawn((
        RunEntity,
        Enemy {
            kind,
            hp,
            max_hp: hp,
            speed,
            damage,
            radius,
            xp_value: xp,
            knockback: Vec2::ZERO,
            hit_flash: 0.0,
            base_scale,
            ai_timer: rng.gen_range(0.0..TAU),
            shoot_timer: rng.gen_range(1.4..2.4),
            orbit_phase: if rng.gen_bool(0.5) { 1.0 } else { -1.0 },
            orbit_hit_cooldown: 0.0,
            base_material: mat.clone(),
            spin_axis,
            spin_speed,
            hover_y,
            boss_cycle,
        },
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::from_xyz(pos_xz.x, hover_y, pos_xz.y).with_scale(Vec3::splat(base_scale)),
    ));

    // Attach crisp glowing neon wireframe edges so every 3D shape reads cleanly!
    entity_cmd.with_children(|parent| {
        parent.spawn((Mesh3d(edge_mesh), MeshMaterial3d(edge_mat)));
    });

    // Progressive visual grandeur across boss tiers (0 -> 0 -> 1 -> 2 -> 3 rings + escalating light!)
    match kind {
        EnemyKind::TankCylinder => {
            entity_cmd.with_children(|parent| {
                parent.spawn((
                    BossRing {
                        speed: 2.6,
                        axis: Vec3::Y,
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_enemy_tank_ring.clone()),
                    Transform::from_scale(Vec3::splat(0.95)).with_rotation(Quat::from_rotation_x(0.25)),
                ));
            });
        }
        EnemyKind::BossWarden => {
            entity_cmd.insert(PointLight {
                color: Color::srgb(1.0, 0.28, 0.84),
                intensity: 120_000.0,
                range: 18.0,
                shadows_enabled: false,
                ..default()
            });
        }
        EnemyKind::BossLancer => {
            entity_cmd.insert(PointLight {
                color: Color::srgb(1.0, 0.56, 0.14),
                intensity: 155_000.0,
                range: 20.0,
                shadows_enabled: false,
                ..default()
            });
        }
        EnemyKind::BossHarbinger => {
            entity_cmd.insert(PointLight {
                color: Color::srgb(0.72, 0.34, 1.0),
                intensity: 195_000.0,
                range: 23.0,
                shadows_enabled: false,
                ..default()
            });
            // Tier III introduces 1 tilted violet-cyan gyro ring
            entity_cmd.with_children(|parent| {
                parent.spawn((
                    BossRing {
                        speed: 2.4,
                        axis: Vec3::new(0.25, 1.0, 0.2).normalize(),
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_boss_harbinger_ring.clone()),
                    Transform::from_scale(Vec3::splat(1.38)).with_rotation(Quat::from_rotation_x(0.45)),
                ));
            });
        }
        EnemyKind::BossCitadel => {
            entity_cmd.insert(PointLight {
                color: Color::srgb(1.0, 0.20, 0.34),
                intensity: 245_000.0,
                range: 26.0,
                shadows_enabled: false,
                ..default()
            });
            // Tier IV escalates to 2 counter-spinning molten crimson siege rings
            entity_cmd.with_children(|parent| {
                parent.spawn((
                    BossRing {
                        speed: 2.1,
                        axis: Vec3::new(0.2, 1.0, 0.15).normalize(),
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_boss_citadel_ring.clone()),
                    Transform::from_scale(Vec3::splat(1.42)).with_rotation(Quat::from_rotation_x(0.50)),
                ));
                parent.spawn((
                    BossRing {
                        speed: -2.6,
                        axis: Vec3::new(0.85, 0.25, 0.35).normalize(),
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_boss_citadel_ring.clone()),
                    Transform::from_scale(Vec3::splat(1.66)).with_rotation(Quat::from_rotation_z(0.65)),
                ));
            });
        }
        EnemyKind::BossDreadnought => {
            entity_cmd.insert(PointLight {
                color: Color::srgb(1.0, 0.45, 0.18),
                intensity: 320_000.0,
                range: 32.0,
                shadows_enabled: false,
                ..default()
            });
            // Tier V Apex Finale: 3 interlocking counter-spinning gold & crimson armillary rings!
            entity_cmd.with_children(|parent| {
                parent.spawn((
                    BossRing {
                        speed: 2.0,
                        axis: Vec3::new(0.3, 1.0, 0.2).normalize(),
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_enemy_boss_ring.clone()),
                    Transform::from_scale(Vec3::splat(1.46)).with_rotation(Quat::from_rotation_x(0.55)),
                ));
                parent.spawn((
                    BossRing {
                        speed: -2.7,
                        axis: Vec3::new(1.0, 0.2, 0.4).normalize(),
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_enemy_boss_ring.clone()),
                    Transform::from_scale(Vec3::splat(1.74)).with_rotation(Quat::from_rotation_z(0.78)),
                ));
                parent.spawn((
                    BossRing {
                        speed: 3.3,
                        axis: Vec3::new(0.4, 0.3, 1.0).normalize(),
                    },
                    Mesh3d(assets.thin_torus.clone()),
                    MeshMaterial3d(assets.mat_boss_citadel_ring.clone()),
                    Transform::from_scale(Vec3::splat(1.98)).with_rotation(Quat::from_rotation_x(-0.95)),
                ));
            });
        }
        _ => {}
    }
}

pub fn wave_director_system(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<RunData>,
    assets: Res<GameAssets>,
    mut sfx: EventWriter<SfxEvent>,
    player_q: Query<&Transform, With<Player>>,
    enemies_q: Query<&Enemy>,
) {
    let Ok(p_tf) = player_q.get_single() else {
        return;
    };
    let dt = time.delta_secs();
    run.elapsed += dt;

    if let Some((_, _, ref mut t)) = run.banner {
        *t -= dt;
        if *t <= 0.0 {
            run.banner = None;
        }
    }

    let elapsed = run.elapsed;
    let p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);
    let scaling = enemy_scaling_for_time(elapsed);
    let (target_wave, wave_cycle, wave_def) = wave_info_for_time(elapsed);

    // Announce rotating 2-3 type swarm wave escalations every 90s (2 waves per 3-minute boss)
    if target_wave > run.wave_index {
        run.wave_index = target_wave;
        let banner_text = if wave_cycle > 1 {
            format!("WAVE {} // {} [TIER {}]", target_wave, wave_def.title, wave_cycle)
        } else {
            format!("WAVE {} // {}", target_wave, wave_def.title)
        };
        run.trigger_banner(banner_text, wave_def.color, 3.2);
    }

    // Spawn escalating tanky Boss every 3 minutes (180 seconds)
    if elapsed >= run.next_boss_time {
        run.next_boss_time += BOSS_SPAWN_INTERVAL_SECS;
        let (boss_kind, cycle) = EnemyKind::boss_for_spawn_index(run.bosses_spawned);
        run.bosses_spawned += 1;

        let mut rng = rand::thread_rng();
        let angle = rng.gen_range(0.0..TAU);
        let pos = p_pos + Vec2::new(angle.cos(), angle.sin()) * 25.0;
        let cycle_hp_mult = 1.0 + (cycle.saturating_sub(1) as f32) * 1.15;
        let cycle_speed_mult = (1.0 + (cycle.saturating_sub(1) as f32) * 0.08).min(1.25);
        let cycle_dmg_mult = 1.0 + (cycle.saturating_sub(1) as f32) * 0.25;
        spawn_enemy_scaled(
            &mut commands,
            &assets,
            boss_kind,
            pos,
            scaling.boss_hp * cycle_hp_mult,
            scaling.speed * cycle_speed_mult,
            scaling.damage * cycle_dmg_mult,
            cycle,
        );
        sfx.send(SfxEvent::BossSpawn);
        run.screen_shake = 0.42 + (boss_kind.boss_tier() as f32) * 0.10;
        let banner_msg = if cycle > 1 {
            format!("WARNING // {} MK-{}", boss_kind.boss_title(), cycle)
        } else {
            format!("WARNING // {}", boss_kind.boss_title())
        };
        run.trigger_banner(banner_msg, boss_kind.boss_color(), 4.2);
    }

    let enemy_cap = max_enemies_for_time(elapsed);
    let mut active_non_boss = enemies_q.iter().filter(|e| !e.kind.is_boss()).count();
    if active_non_boss >= enemy_cap {
        run.spawn_accumulator = run.spawn_accumulator.min(1.0);
        return;
    }

    // Continuous spawning + coordinated mini-packs strictly from this wave's 2-3 type roster
    let spawns_per_sec = (1.85 + elapsed * 0.048).min(9.5);
    run.spawn_accumulator += dt * spawns_per_sec;

    let mut rng = rand::thread_rng();
    let pack_chance = (0.35 + (elapsed / 240.0) * 0.25).min(0.60);
    while run.spawn_accumulator >= 1.0 && active_non_boss < enemy_cap {
        run.spawn_accumulator -= 1.0;
        let kind = wave_def.pick(&mut rng);
        let base_angle = rng.gen_range(0.0..TAU);
        let base_dist = rng.gen_range(22.0..28.5);
        let pack_size = if rng.gen_bool(pack_chance as f64) {
            match kind {
                EnemyKind::TankCylinder | EnemyKind::ShooterTorus => 2,
                _ => {
                    let max_pack = if elapsed >= 120.0 { 4 } else { 3 };
                    rng.gen_range(2..=max_pack)
                }
            }
        } else {
            1
        };

        for _ in 0..pack_size {
            if active_non_boss >= enemy_cap {
                break;
            }
            let a = base_angle + rng.gen_range(-0.14..0.14);
            let d = base_dist + rng.gen_range(-1.8..1.8);
            let pos = p_pos + Vec2::new(a.cos(), a.sin()) * d;
            spawn_enemy_scaled(
                &mut commands,
                &assets,
                kind,
                pos,
                scaling.hp,
                scaling.speed,
                scaling.damage,
                1,
            );
            active_non_boss += 1;
        }
    }
    if active_non_boss >= enemy_cap {
        run.spawn_accumulator = run.spawn_accumulator.min(1.0);
    }

    // Periodic dramatic swarm surges
    run.surge_timer = (run.surge_timer - dt).max(0.0);
    let free_slots = enemy_cap.saturating_sub(active_non_boss);
    if run.surge_timer <= 0.0 && free_slots >= 6 {
        run.surge_timer = (18.0 - elapsed * 0.032).clamp(10.5, 18.0);
        let surge_count = (14 + (elapsed / 16.0) as usize)
            .min(34)
            .min(free_slots);

        if rng.gen_bool(0.55) {
            for i in 0..surge_count {
                let a = (i as f32 / surge_count as f32) * TAU;
                let kind = if i % 4 == 0 {
                    wave_def.surge_escort
                } else {
                    wave_def.surge_primary
                };
                let pos = p_pos + Vec2::new(a.cos(), a.sin()) * 24.5;
                spawn_enemy_scaled(
                    &mut commands,
                    &assets,
                    kind,
                    pos,
                    scaling.hp,
                    scaling.speed,
                    scaling.damage,
                    1,
                );
            }
        } else {
            let base_angle = rng.gen_range(0.0..TAU);
            for i in 0..surge_count {
                let side = if i % 2 == 0 { 0.0 } else { std::f32::consts::PI };
                let spread = rng.gen_range(-0.42..0.42);
                let dist = rng.gen_range(21.5..27.0);
                let a = base_angle + side + spread;
                let kind = if i % 3 == 0 {
                    wave_def.surge_escort
                } else {
                    wave_def.surge_primary
                };
                let pos = p_pos + Vec2::new(a.cos(), a.sin()) * dist;
                spawn_enemy_scaled(
                    &mut commands,
                    &assets,
                    kind,
                    pos,
                    scaling.hp,
                    scaling.speed,
                    scaling.damage,
                    1,
                );
            }
        }
    }
}

pub fn update_enemies_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<SfxEvent>,
    mut player_q: Query<(&Transform, &mut Player), (Without<Enemy>, Without<BossRing>)>,
    mut enemies_q: Query<
        (Entity, &mut Transform, &mut Enemy, &mut MeshMaterial3d<StandardMaterial>),
        Without<BossRing>,
    >,
    mut boss_rings_q: Query<(&mut Transform, &BossRing), Without<Enemy>>,
) {
    let Ok((p_tf, mut player)) = player_q.get_single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);
    let scaling = enemy_scaling_for_time(run.elapsed);
    let enemy_cap = max_enemies_for_time(run.elapsed);
    let (_, _, active_wave) = wave_info_for_time(run.elapsed);

    // Rotate boss/tank child rings
    for (mut ring_tf, ring) in boss_rings_q.iter_mut() {
        ring_tf.rotate_axis(Dir3::new_unchecked(ring.axis), ring.speed * dt);
    }

    // Collect positions for lightweight soft separation
    let mut active_non_boss = enemies_q
        .iter()
        .filter(|(_, _, en, _)| !en.kind.is_boss())
        .count();
    let positions: Vec<(Entity, Vec2, f32)> = enemies_q
        .iter()
        .map(|(e, tf, en, _)| (e, Vec2::new(tf.translation.x, tf.translation.z), en.radius))
        .collect();

    for (entity, mut tf, mut enemy, mut mat) in enemies_q.iter_mut() {
        let mut pos = Vec2::new(tf.translation.x, tf.translation.z);
        let to_player = p_pos - pos;
        let dist = to_player.length();

        // Keep battlefield focused on the current wave's 2-3 enemy types:
        // despawn far stragglers from previous waves, relocate current-wave stragglers onto the
        // active spawn front rather than teleporting them ahead into the player's escape lane.
        if !enemy.kind.is_boss() {
            if dist > 30.0 && !active_wave.contains(enemy.kind) {
                commands.entity(entity).despawn_recursive();
                active_non_boss = active_non_boss.saturating_sub(1);
                continue;
            }
            if dist > 40.0 {
                let dir = to_player.normalize_or_zero();
                pos = p_pos + dir * 25.0;
                tf.translation.x = pos.x;
                tf.translation.z = pos.y;
                continue;
            }
        }

        let dir = to_player.normalize_or_zero();
        enemy.ai_timer += dt;
        enemy.orbit_hit_cooldown = (enemy.orbit_hit_cooldown - dt).max(0.0);

        // Distinct movement AI per 3D shape archetype (projectile damage scales off enemy.damage)
        let desired_vel = match enemy.kind {
            EnemyKind::SpinnerOcta => {
                let perp = Vec2::new(-dir.y, dir.x);
                let weave = (enemy.ai_timer * 4.0).sin() * 0.68;
                (dir + perp * weave).normalize_or_zero() * enemy.speed
            }
            EnemyKind::ShooterTorus => {
                enemy.shoot_timer -= dt;
                if enemy.shoot_timer <= 0.0 && dist < 26.0 {
                    enemy.shoot_timer = 2.1;
                    let dmg = (enemy.damage * 0.78).max(11.0);
                    spawn_enemy_bullet(&mut commands, &assets, pos, dir * 12.6, dmg);
                }
                let perp = Vec2::new(-dir.y, dir.x) * enemy.orbit_phase;
                if dist > 13.5 {
                    (dir + perp * 0.35).normalize_or_zero() * enemy.speed
                } else if dist < 9.5 {
                    (-dir * 0.6 + perp).normalize_or_zero() * enemy.speed
                } else {
                    perp * (enemy.speed * 0.85)
                }
            }
            // Tier I — WARDEN MONOLITH: alternating +/x 4-way cross volleys + forward lunge
            EnemyKind::BossWarden => {
                enemy.shoot_timer -= dt;
                if enemy.shoot_timer <= 0.0 && dist < 28.0 {
                    enemy.shoot_timer = 2.1;
                    enemy.orbit_phase = -enemy.orbit_phase;
                    let phase_shift = if enemy.orbit_phase > 0.0 { 0.0 } else { FRAC_PI_2 * 0.5 };
                    let base_a = dir.y.atan2(dir.x) + phase_shift;
                    let dmg = (enemy.damage * 0.65).max(14.0);
                    for i in 0..4 {
                        let a = base_a + (i as f32) * FRAC_PI_2;
                        let bdir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(&mut commands, &assets, pos + bdir * 1.2, bdir * 11.4, dmg);
                    }
                }
                let lunge = if (enemy.ai_timer % 4.6) > 3.7 { 1.75 } else { 1.0 };
                dir * (enemy.speed * lunge)
            }
            // Tier II — APEX LANCER: high-speed predator dashes + 5-shot aimed fan spread
            EnemyKind::BossLancer => {
                enemy.shoot_timer -= dt;
                if enemy.shoot_timer <= 0.0 && dist < 30.0 {
                    enemy.shoot_timer = 2.0;
                    let base_a = dir.y.atan2(dir.x);
                    let dmg = (enemy.damage * 0.62).max(16.0);
                    for i in -2..=2 {
                        let a = base_a + (i as f32) * 0.20;
                        let bdir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(&mut commands, &assets, pos + bdir * 1.3, bdir * 13.4, dmg);
                    }
                }
                let cycle = enemy.ai_timer % 4.3;
                if cycle > 3.3 {
                    dir * (enemy.speed * 2.35)
                } else {
                    let perp = Vec2::new(-dir.y, dir.x) * enemy.orbit_phase;
                    (dir * 0.85 + perp * 0.35).normalize_or_zero() * enemy.speed
                }
            }
            // Tier III — PRISM HARBINGER: orbital weaving, 8-bolt star bursts & current-wave summons
            EnemyKind::BossHarbinger => {
                enemy.shoot_timer -= dt;
                if enemy.shoot_timer <= 0.0 {
                    enemy.shoot_timer = 2.1;
                    enemy.orbit_phase = -enemy.orbit_phase;
                    let offset = enemy.ai_timer * 0.48;
                    let dmg = (enemy.damage * 0.60).max(16.0);
                    for i in 0..8 {
                        let a = offset + (i as f32 / 8.0) * TAU;
                        let bdir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(&mut commands, &assets, pos + bdir * 1.4, bdir * 11.6, dmg);
                    }
                    // Summon up to 2 current-wave escorts on alternating volleys (respects roster & time-scaled cap)
                    if enemy.orbit_phase > 0.0 && active_non_boss < enemy_cap {
                        let perp = Vec2::new(-dir.y, dir.x);
                        for sign in [-1.0_f32, 1.0] {
                            if active_non_boss >= enemy_cap {
                                break;
                            }
                            spawn_enemy_scaled(
                                &mut commands,
                                &assets,
                                active_wave.surge_primary,
                                pos + perp * (sign * 2.4),
                                scaling.hp * 0.85,
                                scaling.speed,
                                scaling.damage,
                                1,
                            );
                            active_non_boss += 1;
                        }
                    }
                }
                let perp = Vec2::new(-dir.y, dir.x) * enemy.orbit_phase;
                if dist > 14.0 {
                    (dir + perp * 0.4).normalize_or_zero() * enemy.speed
                } else if dist < 8.5 {
                    (-dir * 0.4 + perp).normalize_or_zero() * enemy.speed
                } else {
                    (dir * 0.25 + perp).normalize_or_zero() * enemy.speed
                }
            }
            // Tier IV — CRUCIBLE CITADEL: relentless armored advance + alternating 10-way gear volleys
            EnemyKind::BossCitadel => {
                enemy.shoot_timer -= dt;
                if enemy.shoot_timer <= 0.0 {
                    enemy.shoot_timer = 1.85;
                    enemy.orbit_phase = -enemy.orbit_phase;
                    let phase_shift = if enemy.orbit_phase > 0.0 { 0.0 } else { TAU / 20.0 };
                    let dmg = (enemy.damage * 0.58).max(18.0);
                    for i in 0..10 {
                        let a = phase_shift + (i as f32 / 10.0) * TAU;
                        let bdir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(&mut commands, &assets, pos + bdir * 1.6, bdir * 11.3, dmg);
                    }
                }
                let surge = if (enemy.ai_timer % 6.2) > 5.0 { 1.75 } else { 1.0 };
                dir * (enemy.speed * surge)
            }
            // Tier V — OMEGA DREADNOUGHT: 14-way spiral bullet storm + aimed 3-bolt lance + surges
            EnemyKind::BossDreadnought => {
                enemy.shoot_timer -= dt;
                if enemy.shoot_timer <= 0.0 {
                    enemy.shoot_timer = 2.0;
                    let count = 14;
                    let offset = enemy.ai_timer * 0.65;
                    let dmg = (enemy.damage * 0.56).max(20.0);
                    for i in 0..count {
                        let a = offset + (i as f32 / count as f32) * TAU;
                        let bdir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(&mut commands, &assets, pos + bdir * 1.8, bdir * 11.8, dmg);
                    }
                    // Aimed 3-bolt apex lance straight at the player
                    let base_a = dir.y.atan2(dir.x);
                    for i in -1..=1 {
                        let a = base_a + (i as f32) * 0.14;
                        let bdir = Vec2::new(a.cos(), a.sin());
                        spawn_enemy_bullet(&mut commands, &assets, pos + bdir * 1.9, bdir * 14.5, dmg);
                    }
                }
                let surge = if (enemy.ai_timer % 5.2) > 4.0 { 2.1 } else { 1.0 };
                dir * (enemy.speed * surge)
            }
            _ => dir * enemy.speed,
        };

        // Soft separation from neighbors (fast O(N) scan capped at nearby checks)
        let mut sep = Vec2::ZERO;
        let my_r = enemy.radius;
        for &(other_e, other_pos, other_r) in positions.iter() {
            if other_e == entity {
                continue;
            }
            let delta = pos - other_pos;
            let min_d = (my_r + other_r) * 0.88;
            let d2 = delta.length_squared();
            if d2 > 0.0001 && d2 < min_d * min_d {
                let d = d2.sqrt();
                sep += (delta / d) * (min_d - d) * 3.8;
            }
        }
        if sep.length_squared() > 64.0 {
            sep = sep.normalize() * 8.0;
        }

        // Apply movement + knockback decay
        let vel = desired_vel + sep + enemy.knockback;
        pos += vel * dt;
        enemy.knockback *= (-9.5 * dt).exp();

        tf.translation.x = pos.x;
        tf.translation.z = pos.y;
        tf.translation.y = enemy.hover_y + (enemy.ai_timer * 3.2).sin() * 0.1;

        // Distinct 3D rotations
        if enemy.kind == EnemyKind::DartPyramid {
            let yaw = (-dir.x).atan2(-dir.y);
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-FRAC_PI_2);
        } else if enemy.kind == EnemyKind::BossLancer {
            let yaw = (-dir.x).atan2(-dir.y);
            let bank = (enemy.ai_timer * 2.8).sin() * 0.24;
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(bank);
        } else if enemy.spin_speed > 0.0 {
            tf.rotate_axis(Dir3::new_unchecked(enemy.spin_axis), enemy.spin_speed * dt);
        }

        // Hit-flash recovery & scale punch
        if enemy.hit_flash > 0.0 {
            enemy.hit_flash -= dt;
            let punch = 1.0 + (enemy.hit_flash / 0.08).clamp(0.0, 1.0) * 0.22;
            tf.scale = Vec3::splat(enemy.base_scale * punch);
            if enemy.hit_flash <= 0.0 {
                *mat = MeshMaterial3d(enemy.base_material.clone());
                tf.scale = Vec3::splat(enemy.base_scale);
            }
        }

        // Contact damage against Player
        if dist < enemy.radius + 0.72 && player.invuln_timer <= 0.0 {
            player.hp = (player.hp - enemy.damage).max(0.0);
            player.invuln_timer = 0.42;
            player.hit_flash_timer = 0.32;
            run.screen_shake = (run.screen_shake + 0.55).min(1.0);
            sfx.send(SfxEvent::PlayerHurt);
        }
    }
}

fn spawn_enemy_bullet(
    commands: &mut Commands,
    assets: &GameAssets,
    pos: Vec2,
    velocity: Vec2,
    damage: f32,
) {
    commands.spawn((
        RunEntity,
        EnemyProjectile {
            velocity,
            damage,
            radius: 0.42,
            lifetime: 4.0,
        },
        Mesh3d(assets.sphere.clone()),
        MeshMaterial3d(assets.mat_proj_enemy.clone()),
        Transform::from_xyz(pos.x, 1.0, pos.y).with_scale(Vec3::splat(0.65)),
    ));
}

pub fn update_enemy_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<SfxEvent>,
    mut player_q: Query<(&Transform, &mut Player), Without<EnemyProjectile>>,
    mut bullets_q: Query<(Entity, &mut Transform, &mut EnemyProjectile)>,
) {
    let dt = time.delta_secs();
    let mut player_opt = player_q.get_single_mut().ok();

    for (entity, mut tf, mut proj) in bullets_q.iter_mut() {
        proj.lifetime -= dt;
        tf.translation.x += proj.velocity.x * dt;
        tf.translation.z += proj.velocity.y * dt;

        if proj.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }

        if let Some((p_tf, ref mut player)) = player_opt {
            let d = Vec2::new(
                tf.translation.x - p_tf.translation.x,
                tf.translation.z - p_tf.translation.z,
            )
            .length();
            if d < proj.radius + 0.65 {
                if player.invuln_timer <= 0.0 {
                    player.hp = (player.hp - proj.damage).max(0.0);
                    player.invuln_timer = 0.40;
                    player.hit_flash_timer = 0.32;
                    run.screen_shake = (run.screen_shake + 0.45).min(1.0);
                    sfx.send(SfxEvent::PlayerHurt);
                }
                commands.entity(entity).despawn();
            }
        }
    }
}

/// Handles enemy death, shatter explosions, Splitter mitosis, and loot drops.
pub fn cleanup_dead_enemies(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosion_ev: EventWriter<SpawnExplosionEvent>,
    enemies_q: Query<(Entity, &Transform, &Enemy)>,
) {
    let mut rng = rand::thread_rng();
    let enemy_cap = max_enemies_for_time(run.elapsed);
    let mut alive_non_boss = enemies_q
        .iter()
        .filter(|(_, _, e)| e.hp > 0.0 && !e.kind.is_boss())
        .count();

    for (entity, tf, enemy) in enemies_q.iter() {
        if enemy.hp > 0.0 {
            continue;
        }

        let pos = Vec2::new(tf.translation.x, tf.translation.z);
        run.kills += 1;
        sfx.send(SfxEvent::EnemyDie);

        let color_idx = match enemy.kind {
            EnemyKind::SwarmCube => 1,
            EnemyKind::DartPyramid => 2,
            EnemyKind::SpinnerOcta => 3,
            EnemyKind::TankCylinder => 4,
            EnemyKind::SplitterCapsule => 6,
            EnemyKind::ShooterTorus => 2,
            EnemyKind::BossWarden => 1,
            EnemyKind::BossLancer => 2,
            EnemyKind::BossHarbinger => 3,
            EnemyKind::BossCitadel => 4,
            EnemyKind::BossDreadnought => 6,
        };

        let is_boss = enemy.kind.is_boss();
        let tier = enemy.kind.boss_tier();
        explosion_ev.send(SpawnExplosionEvent {
            pos: tf.translation,
            color_idx,
            count: if is_boss { 18 + tier * 5 } else { 8 },
            speed: if is_boss { 11.0 + tier as f32 * 1.1 } else { 7.5 },
            scale: if is_boss { 1.05 + tier as f32 * 0.1 } else { 0.8 },
        });

        if is_boss {
            run.bosses_defeated += 1;
            run.screen_shake = (0.55 + tier as f32 * 0.10).min(1.0);
            run.trigger_banner(
                format!("{} SHATTERED!", enemy.kind.boss_short_name()),
                enemy.kind.boss_color(),
                3.2,
            );
            // Escalating tiered boss loot (XP orbs + Magnet; heals & bombs are rare map finds only)
            if tier >= 2 {
                spawn_pickup(&mut commands, &assets, PickupKind::MagnetOrb, pos + Vec2::new(-1.3, 0.0));
            }
            let xp_drops = (tier + 2).clamp(3, 7);
            for i in 0..xp_drops {
                let a = (i as f32 / xp_drops as f32) * TAU;
                spawn_pickup(
                    &mut commands,
                    &assets,
                    PickupKind::XpLarge,
                    pos + Vec2::new(a.cos(), a.sin()) * 1.9,
                );
            }
        } else {
            // Splitter spawns up to 2 scaled mini cubes on death (respects time-scaled cap)
            if enemy.kind == EnemyKind::SplitterCapsule {
                let split_scale = enemy_scaling_for_time(run.elapsed);
                for sign in [-1.0_f32, 1.0] {
                    if alive_non_boss >= enemy_cap {
                        break;
                    }
                    spawn_enemy_scaled(
                        &mut commands,
                        &assets,
                        EnemyKind::SwarmCube,
                        pos + Vec2::new(sign * 0.9, 0.3 * sign),
                        split_scale.hp * 0.65,
                        split_scale.speed,
                        split_scale.damage * 0.85,
                        1,
                    );
                    alive_non_boss += 1;
                }
            }

            // XP Orb drop (all XP orbs look uniformly green)
            let xp_kind = if enemy.xp_value >= 8.0 {
                PickupKind::XpLarge
            } else if enemy.xp_value >= 4.0 {
                PickupKind::XpMedium
            } else {
                PickupKind::XpSmall
            };
            spawn_pickup(&mut commands, &assets, xp_kind, pos);

            // Rare magnet drop only (heals and bombs are strictly rare map spawns)
            let roll: f32 = rng.gen();
            if roll < 0.008 {
                spawn_pickup(&mut commands, &assets, PickupKind::MagnetOrb, pos + Vec2::new(-0.6, 0.4));
            }
        }

        commands.entity(entity).despawn_recursive();
    }

}
