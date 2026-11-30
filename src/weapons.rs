use std::f32::consts::{FRAC_PI_2, TAU};
use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::components::*;
use crate::meshes::GameAssets;

/// Fires all auto-weapons on their individual cooldowns.
pub fn weapon_firing_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosion_ev: EventWriter<SpawnExplosionEvent>,
    mut player_q: Query<(&Transform, &mut Player)>,
    mut enemies_q: Query<
        (Entity, &Transform, &mut Enemy, &mut MeshMaterial3d<StandardMaterial>),
        Without<Player>,
    >,
) {
    let Ok((p_tf, mut player)) = player_q.get_single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);
    let dmg_mult = player.damage_mult;
    let cd_mult = player.cooldown_mult;
    let facing = player.facing;

    // Collect enemy snapshot for targeting
    let enemy_positions: Vec<(Entity, Vec2, f32)> = enemies_q
        .iter()
        .filter(|(_, _, e, _)| e.hp > 0.0)
        .map(|(ent, tf, e, _)| (ent, Vec2::new(tf.translation.x, tf.translation.z), e.radius))
        .collect();

    let nearest_dir = player
        .target_enemy
        .and_then(|target| enemy_positions.iter().find(|(e, _, _)| *e == target))
        .or_else(|| {
            enemy_positions.iter().min_by(|a, b| {
                a.1.distance_squared(p_pos)
                    .partial_cmp(&b.1.distance_squared(p_pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        })
        .map(|(_, pos, _)| (*pos - p_pos).normalize_or_zero())
        .filter(|v| v.length_squared() > 0.01)
        .unwrap_or(facing);

    let mut rng = rand::thread_rng();

    for slot in player.weapons.iter_mut() {
        if slot.kind == WeaponKind::OrbitBlades {
            continue; // Continuous orbiting blades handled in update_orbit_blades
        }

        slot.cooldown -= dt;
        if slot.cooldown > 0.0 {
            continue;
        }

        let lvl = slot.level;
        let tier = WeaponKind::tier_for_level(lvl);
        match slot.kind {
            WeaponKind::PulseBolt => {
                let base_cd = match lvl {
                    1 => 0.72,
                    2 => 0.66,
                    3 => 0.60,
                    4 => 0.55,
                    5 => 0.48,
                    6 => 0.44,
                    7 => 0.40,
                    8 => 0.36,
                    _ => 0.30,
                };
                slot.cooldown = base_cd * cd_mult;

                let count = match lvl {
                    1 => 1,
                    2 => 2,
                    3 => 3,
                    4 => 4,
                    5 => 5,
                    6 => 6,
                    7 => 6,
                    8 => 7,
                    _ => 8,
                };
                let pierce = match lvl {
                    1 | 2 => 1,
                    3 | 4 => 2,
                    5 | 6 => 3,
                    7 | 8 => 4,
                    _ => 5,
                };
                let base_dmg = match lvl {
                    1 => 20.0,
                    2 => 25.0,
                    3 => 30.0,
                    4 => 36.0,
                    5 => 45.0,
                    6 => 52.0,
                    7 => 60.0,
                    8 => 68.0,
                    _ => 82.0,
                };
                let damage = base_dmg * dmg_mult;
                let speed = if tier == 2 {
                    30.0
                } else if tier == 1 {
                    27.0
                } else {
                    24.0
                };
                let splash_radius = match lvl {
                    1..=4 => 0.0,
                    5 => 2.0,
                    6 => 2.15,
                    7 => 2.30,
                    8 => 2.50,
                    _ => 3.0,
                };
                let bolt_scale = if tier == 2 {
                    Vec3::new(1.55, 1.70, 1.55)
                } else if tier == 1 {
                    Vec3::new(1.28, 1.38, 1.28)
                } else {
                    Vec3::ONE
                };
                let bolt_radius = if tier == 2 {
                    0.62
                } else if tier == 1 {
                    0.54
                } else {
                    0.45
                };
                let mat = assets.pulse_mat(tier);
                let base_angle = nearest_dir.y.atan2(nearest_dir.x);
                let spread = if tier >= 1 { 0.125 } else { 0.14 };

                for i in 0..count {
                    let offset = (i as f32 - (count - 1) as f32 * 0.5) * spread;
                    let a = base_angle + offset;
                    let dir = Vec2::new(a.cos(), a.sin());
                    let yaw = (-dir.x).atan2(-dir.y);
                    commands.spawn((
                        RunEntity,
                        PlayerProjectile {
                            velocity: dir * speed,
                            damage,
                            radius: bolt_radius,
                            lifetime: if tier == 2 { 1.8 } else { 1.5 },
                            pierce,
                            hit_entities: Vec::new(),
                            homing: tier == 2,
                            splash_radius,
                            turn_rate: if tier == 2 { 3.2 } else { 0.0 },
                            tier,
                            cluster_splits: 0,
                            is_cone_mesh: false,
                        },
                        Mesh3d(assets.bolt_capsule.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(p_pos.x + dir.x * 0.8, 1.0, p_pos.y + dir.y * 0.8)
                            .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(FRAC_PI_2))
                            .with_scale(bolt_scale),
                    ));
                }

                // LV.9 APEX EVOLUTION: bonus 3-bolt rear golden tail salvo for 360° suppression!
                if tier == 2 {
                    let rear_base = base_angle + std::f32::consts::PI;
                    for i in -1..=1 {
                        let a = rear_base + (i as f32) * 0.24;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let yaw = (-dir.x).atan2(-dir.y);
                        commands.spawn((
                            RunEntity,
                            PlayerProjectile {
                                velocity: dir * speed,
                                damage: damage * 0.85,
                                radius: bolt_radius,
                                lifetime: 1.65,
                                pierce,
                                hit_entities: Vec::new(),
                                homing: true,
                                splash_radius,
                                turn_rate: 3.2,
                                tier,
                                cluster_splits: 0,
                                is_cone_mesh: false,
                            },
                            Mesh3d(assets.bolt_capsule.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(p_pos.x + dir.x * 0.8, 1.0, p_pos.y + dir.y * 0.8)
                                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(FRAC_PI_2))
                                .with_scale(bolt_scale * 0.9),
                        ));
                    }
                }
                sfx.send(SfxEvent::PulseFire);
            }

            WeaponKind::PlasmaNova => {
                let base_cd = match lvl {
                    1 => 3.40,
                    2 => 3.10,
                    3 => 2.80,
                    4 => 2.55,
                    5 => 2.25,
                    6 => 2.05,
                    7 => 1.88,
                    8 => 1.72,
                    _ => 1.50,
                };
                slot.cooldown = base_cd * cd_mult;

                let max_radius = match lvl {
                    1 => 7.2,
                    2 => 8.4,
                    3 => 9.6,
                    4 => 10.8,
                    5 => 12.5,
                    6 => 13.6,
                    7 => 14.8,
                    8 => 16.0,
                    _ => 18.5,
                };
                let base_dmg = match lvl {
                    1 => 30.0,
                    2 => 40.0,
                    3 => 52.0,
                    4 => 66.0,
                    5 => 82.0,
                    6 => 96.0,
                    7 => 112.0,
                    8 => 130.0,
                    _ => 155.0,
                };
                let damage = base_dmg * dmg_mult;
                let knockback = 12.0 + lvl as f32 * 2.0;
                let expand_speed = 22.0 + lvl as f32 * 1.6;
                let mat = assets.nova_mat(tier);
                let y_scale = if tier == 2 {
                    0.78
                } else if tier == 1 {
                    0.62
                } else {
                    0.45
                };

                // LV.1-4: 1 cyan ring | LV.5-8: 2 staggered violet echo rings | LV.9: 3 cascading golden supernova rings
                let cascade: &[(f32, f32)] = match tier {
                    0 => &[(0.0, 1.0)],
                    1 => &[(0.0, 1.0), (0.22, 0.70)],
                    _ => &[(0.0, 1.0), (0.16, 0.74), (0.32, 0.58)],
                };
                for &(delay, dmg_frac) in cascade {
                    let init_scale = if delay > 0.0 {
                        Vec3::splat(0.001)
                    } else {
                        Vec3::new(0.8, y_scale, 0.8)
                    };
                    commands.spawn((
                        RunEntity,
                        PlasmaNovaWave {
                            current_radius: 0.8,
                            max_radius,
                            expand_speed,
                            damage: damage * dmg_frac,
                            knockback,
                            hit_entities: Vec::new(),
                            delay,
                            y_scale,
                        },
                        Mesh3d(assets.thin_torus.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(p_pos.x, 0.55, p_pos.y).with_scale(init_scale),
                    ));
                }
                if tier == 2 {
                    explosion_ev.send(SpawnExplosionEvent {
                        pos: Vec3::new(p_pos.x, 1.0, p_pos.y),
                        color_idx: GameAssets::weapon_particle_color(tier),
                        count: 14,
                        speed: 12.5,
                        scale: 0.95,
                    });
                }
                run.screen_shake = (run.screen_shake + 0.18 + tier as f32 * 0.08).min(0.85);
                sfx.send(SfxEvent::NovaBoom);
            }

            WeaponKind::ArcLightning => {
                let base_cd = match lvl {
                    1 => 2.20,
                    2 => 2.00,
                    3 => 1.80,
                    4 => 1.65,
                    5 => 1.45,
                    6 => 1.32,
                    7 => 1.20,
                    8 => 1.08,
                    _ => 0.90,
                };
                slot.cooldown = base_cd * cd_mult;

                let strikes = match lvl {
                    1 => 1,
                    2 => 2,
                    3 => 2,
                    4 => 3,
                    5 => 4,
                    6 => 4,
                    7 => 5,
                    8 => 6,
                    _ => 8,
                };
                let bounces = match lvl {
                    1 => 1,
                    2 => 2,
                    3 => 3,
                    4 => 3,
                    5 => 4,
                    6 => 5,
                    7 => 5,
                    8 => 6,
                    _ => 7,
                };
                let base_dmg = match lvl {
                    1 => 32.0,
                    2 => 42.0,
                    3 => 52.0,
                    4 => 64.0,
                    5 => 82.0,
                    6 => 96.0,
                    7 => 112.0,
                    8 => 128.0,
                    _ => 155.0,
                };
                let damage = base_dmg * dmg_mult;
                let bounce_range = if tier == 2 {
                    12.5
                } else if tier == 1 {
                    10.5
                } else {
                    8.5
                };
                let thunder_radius = match lvl {
                    1..=4 => 0.0,
                    5 => 3.2,
                    6 => 3.5,
                    7 => 3.8,
                    8 => 4.1,
                    _ => 4.4,
                };

                let mut candidates: Vec<(Entity, Vec2)> = enemy_positions
                    .iter()
                    .filter(|(_, pos, _)| pos.distance(p_pos) < 23.0)
                    .map(|&(e, pos, _)| (e, pos))
                    .collect();

                if candidates.is_empty() {
                    slot.cooldown = 0.4;
                    continue;
                }
                candidates.shuffle(&mut rng);
                let mut struck_any = false;
                let spark_color = GameAssets::weapon_particle_color(tier);
                let ring_mat = assets.nova_mat(tier);

                for &(first_e, first_pos) in candidates.iter().take(strikes) {
                    struck_any = true;
                    let mut chain_targets = vec![(first_e, first_pos)];
                    let mut last_pos = first_pos;

                    for _ in 0..bounces {
                        let next = enemy_positions
                            .iter()
                            .filter(|(e, pos, _)| {
                                !chain_targets.iter().any(|(ce, _)| ce == e)
                                    && pos.distance(last_pos) < bounce_range
                            })
                            .min_by(|a, b| {
                                a.1.distance_squared(last_pos)
                                    .partial_cmp(&b.1.distance_squared(last_pos))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            });
                        if let Some(&(ne, npos, _)) = next {
                            chain_targets.push((ne, npos));
                            last_pos = npos;
                        } else {
                            break;
                        }
                    }

                    // Build jagged 3D lightning polyline from sky to first target, then across chain
                    let mut points = Vec::new();
                    let sky = Vec3::new(
                        first_pos.x + rng.gen_range(-1.5..1.5),
                        if tier == 2 { 17.0 } else { 14.0 },
                        first_pos.y + rng.gen_range(-1.5..1.5),
                    );
                    let ground_hit = Vec3::new(first_pos.x, 1.0, first_pos.y);
                    append_jagged_segment(&mut points, sky, ground_hit, 5, 0.75, &mut rng);

                    for pair in chain_targets.windows(2) {
                        let a = Vec3::new(pair[0].1.x, 1.1, pair[0].1.y);
                        let b = Vec3::new(pair[1].1.x, 1.1, pair[1].1.y);
                        append_jagged_segment(&mut points, a, b, 4, 0.55, &mut rng);
                    }

                    let bolt_life = if tier == 2 {
                        0.30
                    } else if tier == 1 {
                        0.26
                    } else {
                        0.22
                    };
                    commands.spawn((
                        RunEntity,
                        LightningBoltVisual {
                            points,
                            lifetime: bolt_life,
                            max_lifetime: bolt_life,
                            tier,
                        },
                    ));

                    // Apply lightning damage + LV.5 Violet Thunderclap / LV.9 Golden Solar Shockwaves!
                    for (idx, &(ent, pos)) in chain_targets.iter().enumerate() {
                        if let Ok((_, _, mut enemy, mut mat)) = enemies_q.get_mut(ent) {
                            let chain_dmg = damage * (0.88_f32).powi(idx as i32);
                            enemy.hp -= chain_dmg;
                            enemy.hit_flash = 0.09;
                            *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                            explosion_ev.send(SpawnExplosionEvent {
                                pos: Vec3::new(pos.x, 1.0, pos.y),
                                color_idx: spark_color,
                                count: if tier == 2 { 7 } else { 5 },
                                speed: 7.0,
                                scale: if tier == 2 { 0.85 } else { 0.68 },
                            });
                        }

                        // LV.5-8 triggers AoE Thunderclap on primary strike; LV.9 triggers on EVERY strike & bounce!
                        let do_thunder = thunder_radius > 0.0 && (tier == 2 || idx == 0);
                        if do_thunder {
                            let blast_dmg = damage * if tier == 2 { 0.65 } else { 0.60 };
                            for (aoe_ent, aoe_tf, mut aoe_enemy, mut aoe_mat) in enemies_q.iter_mut() {
                                if aoe_ent == ent || aoe_enemy.hp <= 0.0 {
                                    continue;
                                }
                                let aoe_pos = Vec2::new(aoe_tf.translation.x, aoe_tf.translation.z);
                                if aoe_pos.distance(pos) <= thunder_radius + aoe_enemy.radius {
                                    aoe_enemy.hp -= blast_dmg;
                                    aoe_enemy.hit_flash = 0.08;
                                    *aoe_mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                                }
                            }
                            commands.spawn((
                                RunEntity,
                                ShockRingVisual {
                                    start_radius: 0.45,
                                    end_radius: thunder_radius,
                                    lifetime: 0.24,
                                    max_lifetime: 0.24,
                                },
                                Mesh3d(assets.thin_torus.clone()),
                                MeshMaterial3d(ring_mat.clone()),
                                Transform::from_xyz(pos.x, 0.55, pos.y).with_scale(Vec3::splat(0.45)),
                            ));
                        }
                    }
                }

                if struck_any {
                    sfx.send(SfxEvent::Lightning);
                }
            }

            WeaponKind::SeekingShards => {
                let base_cd = match lvl {
                    1 => 1.85,
                    2 => 1.70,
                    3 => 1.55,
                    4 => 1.42,
                    5 => 1.25,
                    6 => 1.14,
                    7 => 1.04,
                    8 => 0.94,
                    _ => 0.82,
                };
                slot.cooldown = base_cd * cd_mult;

                let count = match lvl {
                    1 => 1,
                    2 => 2,
                    3 => 3,
                    4 => 4,
                    5 => 5,
                    6 => 6,
                    7 => 6,
                    8 => 7,
                    _ => 8,
                };
                let pierce = match lvl {
                    1..=4 => 1,
                    5..=7 => 2,
                    _ => 3,
                };
                let base_dmg = match lvl {
                    1 => 28.0,
                    2 => 36.0,
                    3 => 45.0,
                    4 => 55.0,
                    5 => 72.0,
                    6 => 84.0,
                    7 => 98.0,
                    8 => 114.0,
                    _ => 138.0,
                };
                let damage = base_dmg * dmg_mult;
                let splash = match lvl {
                    1 => 2.6,
                    2 => 3.0,
                    3 => 3.4,
                    4 => 3.8,
                    5 => 4.4,
                    6 => 4.7,
                    7 => 5.0,
                    8 => 5.4,
                    _ => 6.2,
                };
                let speed = if tier == 2 {
                    23.0
                } else if tier == 1 {
                    20.0
                } else {
                    16.5
                };
                let turn_rate = if tier == 2 {
                    11.5
                } else if tier == 1 {
                    10.0
                } else {
                    7.5
                };
                let missile_scale = if tier == 2 {
                    1.05
                } else if tier == 1 {
                    0.85
                } else {
                    0.65
                };
                let (solid_mat, edge_mat) = assets.shard_mats(tier);
                let (mesh, edge_mesh) = if tier == 2 {
                    (assets.star_poly.clone(), assets.edges_star_poly.clone())
                } else {
                    (assets.cone.clone(), assets.edges_cone.clone())
                };

                for i in 0..count {
                    let angle = (i as f32 / count as f32) * TAU + rng.gen_range(-0.28..0.28);
                    let dir = Vec2::new(angle.cos(), angle.sin());
                    let yaw = (-dir.x).atan2(-dir.y);
                    commands
                        .spawn((
                            RunEntity,
                            PlayerProjectile {
                                velocity: dir * speed,
                                damage,
                                radius: if tier == 2 { 0.68 } else if tier == 1 { 0.58 } else { 0.5 },
                                lifetime: 3.1,
                                pierce,
                                hit_entities: Vec::new(),
                                homing: true,
                                splash_radius: splash,
                                turn_rate,
                                tier,
                                cluster_splits: if tier == 2 { 2 } else { 0 },
                                is_cone_mesh: tier < 2,
                            },
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(solid_mat.clone()),
                            Transform::from_xyz(p_pos.x, 1.15, p_pos.y)
                                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-FRAC_PI_2))
                                .with_scale(Vec3::splat(missile_scale)),
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Mesh3d(edge_mesh.clone()),
                                MeshMaterial3d(edge_mat.clone()),
                            ));
                        });
                }
                sfx.send(SfxEvent::ShardFire);
            }

            WeaponKind::LaserBeam => {
                let base_cd = match lvl {
                    1 => 2.50,
                    2 => 2.30,
                    3 => 2.05,
                    4 => 1.85,
                    5 => 1.60,
                    6 => 1.46,
                    7 => 1.34,
                    8 => 1.22,
                    _ => 1.05,
                };
                slot.cooldown = base_cd * cd_mult;

                let beams = match lvl {
                    1 => 1,
                    2 => 2,
                    3 => 2,
                    4 => 3,
                    5 => 4,
                    6 => 4,
                    7 => 5,
                    8 => 6,
                    _ => 8,
                };
                let beam_len = if tier == 2 {
                    40.0
                } else if tier == 1 {
                    32.0
                } else {
                    26.0
                };
                let half_width = match lvl {
                    1 => 0.85,
                    2 => 0.98,
                    3 => 1.12,
                    4 => 1.24,
                    5 => 1.55,
                    6 => 1.68,
                    7 => 1.80,
                    8 => 1.92,
                    _ => 2.25,
                };
                let base_dmg = match lvl {
                    1 => 42.0,
                    2 => 54.0,
                    3 => 68.0,
                    4 => 84.0,
                    5 => 112.0,
                    6 => 130.0,
                    7 => 150.0,
                    8 => 172.0,
                    _ => 215.0,
                };
                let damage = base_dmg * dmg_mult;
                let base_angle = nearest_dir.y.atan2(nearest_dir.x);
                let mat = assets.laser_mat(tier);
                let beam_life = if tier == 2 {
                    0.36
                } else if tier == 1 {
                    0.32
                } else {
                    0.28
                };
                let spark_color = GameAssets::weapon_particle_color(tier);

                for i in 0..beams {
                    let a = base_angle + (i as f32 / beams as f32) * TAU;
                    let dir = Vec2::new(a.cos(), a.sin());
                    let mid = p_pos + dir * (beam_len * 0.5);
                    let yaw = (-dir.x).atan2(-dir.y);
                    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(FRAC_PI_2);

                    commands.spawn((
                        RunEntity,
                        LaserBeamVisual {
                            lifetime: beam_life,
                            max_lifetime: beam_life,
                            base_thickness: half_width * 1.4,
                        },
                        Mesh3d(assets.laser_cylinder.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(mid.x, 1.0, mid.y)
                            .with_rotation(rot)
                            .with_scale(Vec3::new(half_width * 1.4, beam_len, half_width * 1.4)),
                    ));

                    // LV.5+ OVERDRIVE & LV.9 APEX: blazing white-hot inner plasma core inside each ray!
                    if tier >= 1 {
                        let core_t = half_width * if tier == 2 { 0.72 } else { 0.58 };
                        commands.spawn((
                            RunEntity,
                            LaserBeamVisual {
                                lifetime: beam_life * 0.85,
                                max_lifetime: beam_life * 0.85,
                                base_thickness: core_t,
                            },
                            Mesh3d(assets.laser_cylinder.clone()),
                            MeshMaterial3d(assets.mat_proj_laser_core.clone()),
                            Transform::from_xyz(mid.x, 1.02, mid.y)
                                .with_rotation(rot)
                                .with_scale(Vec3::new(core_t, beam_len, core_t)),
                        ));
                    }

                    // Hit every enemy intersecting this beam segment
                    for (_, e_tf, mut enemy, mut mat) in enemies_q.iter_mut() {
                        if enemy.hp <= 0.0 {
                            continue;
                        }
                        let e_pos = Vec2::new(e_tf.translation.x, e_tf.translation.z);
                        let rel = e_pos - p_pos;
                        let proj = rel.dot(dir);
                        if proj >= 0.0 && proj <= beam_len {
                            let closest = p_pos + dir * proj;
                            if e_pos.distance(closest) <= half_width + enemy.radius {
                                enemy.hp -= damage;
                                enemy.hit_flash = 0.08;
                                *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                                let kb_scale = enemy.kind.boss_kb_scale();
                                enemy.knockback += dir * ((4.5 + tier as f32 * 1.5) * kb_scale);
                                if tier >= 1 {
                                    explosion_ev.send(SpawnExplosionEvent {
                                        pos: Vec3::new(e_pos.x, 1.0, e_pos.y),
                                        color_idx: spark_color,
                                        count: 3,
                                        speed: 6.0,
                                        scale: 0.65,
                                    });
                                }
                            }
                        }
                    }
                }

                // LV.9 APEX EVOLUTION: radial golden solar blast ring on fire!
                if tier == 2 {
                    commands.spawn((
                        RunEntity,
                        ShockRingVisual {
                            start_radius: 0.8,
                            end_radius: 10.5,
                            lifetime: 0.30,
                            max_lifetime: 0.30,
                        },
                        Mesh3d(assets.thin_torus.clone()),
                        MeshMaterial3d(assets.nova_mat(2)),
                        Transform::from_xyz(p_pos.x, 0.55, p_pos.y).with_scale(Vec3::splat(0.8)),
                    ));
                    run.screen_shake = (run.screen_shake + 0.25).min(0.85);
                }
                sfx.send(SfxEvent::LaserFire);
            }

            WeaponKind::OrbitBlades => {}
        }
    }
}

fn append_jagged_segment(
    out: &mut Vec<Vec3>,
    a: Vec3,
    b: Vec3,
    steps: usize,
    jitter: f32,
    rng: &mut impl Rng,
) {
    if out.is_empty() {
        out.push(a);
    }
    for i in 1..steps {
        let t = i as f32 / steps as f32;
        let mut pt = a.lerp(b, t);
        pt.x += rng.gen_range(-jitter..jitter);
        pt.z += rng.gen_range(-jitter..jitter);
        out.push(pt);
    }
    out.push(b);
}

/// Keeps Orbit Blades synced to the player's OrbitBlades weapon level & evolution tier,
/// morphing visuals at LV.5 (Hyper Violet octa-sawblades) and LV.9 (dual counter-spinning golden star rings).
pub fn update_orbit_blades(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosion_ev: EventWriter<SpawnExplosionEvent>,
    player_q: Query<(&Transform, &Player), (Without<OrbitBlade>, Without<Enemy>)>,
    mut blades_q: Query<(Entity, &mut Transform, &mut OrbitBlade), Without<Enemy>>,
    mut enemies_q: Query<(&Transform, &mut Enemy, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let Ok((p_tf, player)) = player_q.get_single() else {
        return;
    };
    let lvl = player.weapon_level(WeaponKind::OrbitBlades);
    if lvl == 0 {
        return;
    }

    let tier = WeaponKind::tier_for_level(lvl);
    let angular_speed = match lvl {
        1 => 3.0,
        2 => 3.4,
        3 => 3.8,
        4 => 4.2,
        5 => 5.0,
        6 => 5.4,
        7 => 5.8,
        8 => 6.2,
        _ => 6.8,
    };
    let base_dmg = match lvl {
        1 => 19.0,
        2 => 24.0,
        3 => 30.0,
        4 => 36.0,
        5 => 48.0,
        6 => 56.0,
        7 => 65.0,
        8 => 75.0,
        _ => 92.0,
    };
    let damage = base_dmg * player.damage_mult;
    let hit_cooldown = if tier == 2 {
        0.15
    } else if tier == 1 {
        0.20
    } else {
        0.28
    };

    // Ring specs: (count, orbit_radius, spin_dir, mesh_scale, hit_radius)
    let ring_specs: Vec<(u32, f32, f32, f32, f32)> = match tier {
        0 => vec![(lvl + 1, 2.9 + lvl as f32 * 0.30, 1.0, 0.95, 0.90)],
        1 => {
            let count = match lvl {
                5 | 6 => 6,
                7 => 7,
                _ => 8,
            };
            vec![(count, 4.3 + (lvl - 4) as f32 * 0.22, 1.0, 1.22, 1.08)]
        }
        _ => vec![
            // LV.9 APEX: dual counter-spinning Solar Gold star rings (5 inner + 7 outer = 12 blades!)
            (5, 3.35, 1.18, 1.14, 1.05),
            (7, 5.65, -0.92, 1.34, 1.22),
        ],
    };

    let desired_total: u32 = ring_specs.iter().map(|(c, _, _, _, _)| *c).sum();
    let current_count = blades_q.iter().count() as u32;
    let existing_tier = blades_q.iter().next().map(|(_, _, b)| b.tier);

    if current_count != desired_total || existing_tier != Some(tier) {
        for (ent, _, _) in blades_q.iter() {
            commands.entity(ent).despawn_recursive();
        }
        let (solid_mat, edge_mat) = assets.orbit_mats(tier);
        let (solid_mesh, edge_mesh) = match tier {
            0 => (assets.tetrahedron.clone(), assets.edges_tetrahedron.clone()),
            1 => (assets.octahedron.clone(), assets.edges_octahedron.clone()),
            _ => (assets.star_poly.clone(), assets.edges_star_poly.clone()),
        };

        for &(count, orbit_radius, spin_dir, mesh_scale, hit_radius) in &ring_specs {
            for i in 0..count {
                commands
                    .spawn((
                        RunEntity,
                        OrbitBlade {
                            index: i,
                            total: count,
                            damage,
                            orbit_radius,
                            hit_radius,
                            tier,
                            spin_dir,
                            hit_cooldown,
                        },
                        Mesh3d(solid_mesh.clone()),
                        MeshMaterial3d(solid_mat.clone()),
                        Transform::from_xyz(p_tf.translation.x, 1.0, p_tf.translation.z)
                            .with_scale(Vec3::splat(mesh_scale)),
                    ))
                    .with_children(|parent| {
                        parent.spawn((
                            Mesh3d(edge_mesh.clone()),
                            MeshMaterial3d(edge_mat.clone()),
                        ));
                    });
            }
        }
        return;
    }

    let dt = time.delta_secs();
    run.orbit_angle = (run.orbit_angle + angular_speed * dt) % (TAU * 100.0);
    let p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);

    for (_, mut b_tf, mut blade) in blades_q.iter_mut() {
        blade.damage = damage;
        blade.hit_cooldown = hit_cooldown;
        if tier < 2 {
            blade.orbit_radius = ring_specs[0].1;
        }
        let angle = run.orbit_angle * blade.spin_dir + (blade.index as f32 / blade.total as f32) * TAU;
        let b_pos = p_pos + Vec2::new(angle.cos(), angle.sin()) * blade.orbit_radius;
        b_tf.translation = Vec3::new(b_pos.x, 1.05, b_pos.y);
        b_tf.rotate_y(dt * (8.0 + blade.tier as f32 * 2.5) * blade.spin_dir);
        b_tf.rotate_x(dt * 4.5);

        for (e_tf, mut enemy, mut mat) in enemies_q.iter_mut() {
            if enemy.hp <= 0.0 || enemy.orbit_hit_cooldown > 0.0 {
                continue;
            }
            let e_pos = Vec2::new(e_tf.translation.x, e_tf.translation.z);
            if e_pos.distance(b_pos) < blade.hit_radius + enemy.radius {
                enemy.hp -= blade.damage;
                enemy.hit_flash = 0.08;
                enemy.orbit_hit_cooldown = blade.hit_cooldown;
                *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                let kb_dir = (e_pos - p_pos).normalize_or_zero();
                let kb_scale = enemy.kind.boss_kb_scale();
                enemy.knockback += kb_dir * ((7.5 + blade.tier as f32 * 2.0) * kb_scale);
                if blade.tier >= 1 {
                    explosion_ev.send(SpawnExplosionEvent {
                        pos: Vec3::new(e_pos.x, 1.0, e_pos.y),
                        color_idx: GameAssets::weapon_particle_color(blade.tier),
                        count: 4,
                        speed: 6.5,
                        scale: 0.65,
                    });
                }
                sfx.send(SfxEvent::EnemyHit);
            }
        }
    }
}

/// Moves PlayerProjectiles (Pulse Bolts & Homing Seeking Shards) and resolves hits + splash.
pub fn update_player_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut sfx: EventWriter<SfxEvent>,
    mut explosion_ev: EventWriter<SpawnExplosionEvent>,
    mut proj_q: Query<(Entity, &mut Transform, &mut PlayerProjectile), Without<Enemy>>,
    mut enemies_q: Query<(Entity, &Transform, &mut Enemy, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let dt = time.delta_secs();

    let enemy_targets: Vec<Vec2> = enemies_q
        .iter()
        .filter(|(_, _, e, _)| e.hp > 0.0)
        .map(|(_, tf, _, _)| Vec2::new(tf.translation.x, tf.translation.z))
        .collect();

    for (p_ent, mut p_tf, mut proj) in proj_q.iter_mut() {
        proj.lifetime -= dt;
        if proj.lifetime <= 0.0 {
            commands.entity(p_ent).despawn_recursive();
            continue;
        }

        let mut p_pos = Vec2::new(p_tf.translation.x, p_tf.translation.z);

        // Smooth homing turn for Seeking Shards & LV.9 Apex Pulse Bolts
        if proj.homing {
            if let Some(target) = enemy_targets.iter().min_by(|a, b| {
                a.distance_squared(p_pos)
                    .partial_cmp(&b.distance_squared(p_pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            }) {
                let speed = proj.velocity.length().max(12.0);
                let cur_dir = proj.velocity.normalize_or_zero();
                let desired = (*target - p_pos).normalize_or_zero();
                let new_dir = cur_dir.lerp(desired, (proj.turn_rate * dt).min(1.0)).normalize_or_zero();
                proj.velocity = new_dir * speed;
                let yaw = (-new_dir.x).atan2(-new_dir.y);
                let pitch = if proj.is_cone_mesh { -FRAC_PI_2 } else { FRAC_PI_2 };
                p_tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
            }
        }

        p_pos += proj.velocity * dt;
        p_tf.translation.x = p_pos.x;
        p_tf.translation.z = p_pos.y;

        let mut should_despawn = false;
        let mut splash_center: Option<Vec2> = None;

        for (e_ent, e_tf, mut enemy, mut mat) in enemies_q.iter_mut() {
            if enemy.hp <= 0.0 || proj.hit_entities.contains(&e_ent) {
                continue;
            }
            let e_pos = Vec2::new(e_tf.translation.x, e_tf.translation.z);
            if e_pos.distance(p_pos) < proj.radius + enemy.radius {
                enemy.hp -= proj.damage;
                enemy.hit_flash = 0.08;
                *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                let kb_scale = enemy.kind.boss_kb_scale();
                enemy.knockback += proj.velocity.normalize_or_zero() * (5.5 * kb_scale);
                proj.hit_entities.push(e_ent);
                sfx.send(SfxEvent::EnemyHit);

                if proj.splash_radius > 0.0 {
                    splash_center = Some(p_pos);
                }

                if proj.hit_entities.len() as u32 >= proj.pierce {
                    should_despawn = true;
                    break;
                }
            }
        }

        // Apply splash explosion for Seeking Shards & Overdrive/Apex Pulse Bolts
        if let Some(center) = splash_center {
            let sr = proj.splash_radius;
            for (e_ent, e_tf, mut enemy, mut mat) in enemies_q.iter_mut() {
                if enemy.hp <= 0.0 || proj.hit_entities.contains(&e_ent) {
                    continue;
                }
                let e_pos = Vec2::new(e_tf.translation.x, e_tf.translation.z);
                if e_pos.distance(center) <= sr + enemy.radius {
                    enemy.hp -= proj.damage * 0.7;
                    enemy.hit_flash = 0.08;
                    *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                }
            }
            explosion_ev.send(SpawnExplosionEvent {
                pos: Vec3::new(center.x, 1.0, center.y),
                color_idx: GameAssets::weapon_particle_color(proj.tier),
                count: if proj.tier == 2 { 10 } else { 7 },
                speed: if proj.tier == 2 { 9.0 } else { 7.5 },
                scale: if proj.tier == 2 { 0.90 } else { 0.75 },
            });
            commands.spawn((
                RunEntity,
                ShockRingVisual {
                    start_radius: 0.4,
                    end_radius: sr,
                    lifetime: 0.24,
                    max_lifetime: 0.24,
                },
                Mesh3d(assets.thin_torus.clone()),
                MeshMaterial3d(assets.nova_mat(proj.tier)),
                Transform::from_xyz(center.x, 0.55, center.y).with_scale(Vec3::splat(0.4)),
            ));

            // LV.9 APEX SeekingShards: split into golden homing mini-bomblets on final detonation!
            if should_despawn && proj.cluster_splits > 0 {
                let (solid_mat, edge_mat) = assets.shard_mats(2);
                let mut rng = rand::thread_rng();
                for i in 0..proj.cluster_splits {
                    let a = (i as f32 / proj.cluster_splits as f32) * TAU + rng.gen_range(-0.5..0.5);
                    let dir = Vec2::new(a.cos(), a.sin());
                    let yaw = (-dir.x).atan2(-dir.y);
                    commands
                        .spawn((
                            RunEntity,
                            PlayerProjectile {
                                velocity: dir * 21.0,
                                damage: proj.damage * 0.58,
                                radius: 0.45,
                                lifetime: 1.5,
                                pierce: 1,
                                hit_entities: proj.hit_entities.clone(),
                                homing: true,
                                splash_radius: (sr * 0.65).max(2.6),
                                turn_rate: 12.0,
                                tier: 2,
                                cluster_splits: 0,
                                is_cone_mesh: true,
                            },
                            Mesh3d(assets.cone.clone()),
                            MeshMaterial3d(solid_mat.clone()),
                            Transform::from_xyz(center.x, 1.1, center.y)
                                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-FRAC_PI_2))
                                .with_scale(Vec3::splat(0.62)),
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Mesh3d(assets.edges_cone.clone()),
                                MeshMaterial3d(edge_mat.clone()),
                            ));
                        });
                }
            }
        }

        if should_despawn {
            commands.entity(p_ent).despawn_recursive();
        }
    }
}

/// Expands Plasma Nova torus shockwaves & decays Lightning / Laser visuals.
pub fn update_weapon_effects(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut sfx: EventWriter<SfxEvent>,
    mut waves_q: Query<(Entity, &mut Transform, &mut PlasmaNovaWave), Without<Enemy>>,
    mut enemies_q: Query<(Entity, &Transform, &mut Enemy, &mut MeshMaterial3d<StandardMaterial>)>,
    mut lightning_q: Query<(Entity, &mut LightningBoltVisual)>,
    mut laser_q: Query<(Entity, &mut Transform, &mut LaserBeamVisual), (Without<PlasmaNovaWave>, Without<Enemy>)>,
) {
    let dt = time.delta_secs();

    for (w_ent, mut w_tf, mut wave) in waves_q.iter_mut() {
        if wave.delay > 0.0 {
            wave.delay -= dt;
            w_tf.scale = Vec3::splat(0.001);
            continue;
        }
        wave.current_radius += wave.expand_speed * dt;
        let center = Vec2::new(w_tf.translation.x, w_tf.translation.z);
        w_tf.scale = Vec3::new(wave.current_radius, wave.y_scale, wave.current_radius);

        for (e_ent, e_tf, mut enemy, mut mat) in enemies_q.iter_mut() {
            if enemy.hp <= 0.0 || wave.hit_entities.contains(&e_ent) {
                continue;
            }
            let e_pos = Vec2::new(e_tf.translation.x, e_tf.translation.z);
            if e_pos.distance(center) <= wave.current_radius + enemy.radius {
                enemy.hp -= wave.damage;
                enemy.hit_flash = 0.09;
                *mat = MeshMaterial3d(assets.mat_hit_flash.clone());
                let kb_dir = (e_pos - center).normalize_or_zero();
                let kb_scale = enemy.kind.boss_kb_scale();
                enemy.knockback += kb_dir * (wave.knockback * kb_scale);
                wave.hit_entities.push(e_ent);
                sfx.send(SfxEvent::EnemyHit);
            }
        }

        if wave.current_radius >= wave.max_radius {
            commands.entity(w_ent).despawn();
        }
    }

    for (ent, mut bolt) in lightning_q.iter_mut() {
        bolt.lifetime -= dt;
        if bolt.lifetime <= 0.0 {
            commands.entity(ent).despawn();
        }
    }

    for (ent, mut tf, mut laser) in laser_q.iter_mut() {
        laser.lifetime -= dt;
        if laser.lifetime <= 0.0 {
            commands.entity(ent).despawn();
        } else {
            let frac = (laser.lifetime / laser.max_lifetime).clamp(0.0, 1.0);
            let t = laser.base_thickness * frac;
            tf.scale.x = t;
            tf.scale.z = t;
        }
    }
}

/// Builds 3 distinct upgrade choices for the Level-Up modal.
pub fn generate_upgrade_choices(player: &Player) -> Vec<UpgradeKind> {
    let mut pool = Vec::new();
    for &w in WeaponKind::ALL.iter() {
        if player.weapon_level(w) < WeaponKind::MAX_LEVEL {
            pool.push(UpgradeKind::Weapon(w));
        }
    }
    for &p in PassiveKind::ALL.iter() {
        if player.passive_level(p) < PassiveKind::MAX_LEVEL {
            pool.push(UpgradeKind::Passive(p));
        }
    }

    let mut rng = rand::thread_rng();
    pool.shuffle(&mut rng);

    let mut chosen: Vec<UpgradeKind> = pool.into_iter().take(3).collect();
    while chosen.len() < 3 {
        chosen.push(UpgradeKind::HealBurst);
    }
    chosen
}

pub fn apply_upgrade_system(
    mut events: EventReader<SelectUpgradeEvent>,
    mut run: ResMut<RunData>,
    mut next_state: ResMut<NextState<GameState>>,
    mut sfx: EventWriter<SfxEvent>,
    mut player_q: Query<&mut Player>,
) {
    for SelectUpgradeEvent(idx) in events.read() {
        let Some(&choice) = run.upgrade_choices.get(*idx) else {
            continue;
        };
        let Ok(mut player) = player_q.get_single_mut() else {
            continue;
        };

        match choice {
            UpgradeKind::Weapon(kind) => {
                let new_level = if let Some(slot) = player.weapons.iter_mut().find(|w| w.kind == kind) {
                    slot.level = (slot.level + 1).min(WeaponKind::MAX_LEVEL);
                    slot.cooldown = slot.cooldown.min(0.15);
                    slot.level
                } else {
                    player.weapons.push(WeaponSlot::new(kind));
                    1
                };
                if new_level == WeaponKind::OVERDRIVE_LEVEL {
                    run.trigger_banner(
                        format!("OVERDRIVE EVOLVED // {}", kind.name()),
                        WeaponKind::tier_color(1),
                        3.4,
                    );
                    run.screen_shake = (run.screen_shake + 0.45).min(1.0);
                } else if new_level == WeaponKind::APEX_LEVEL {
                    run.trigger_banner(
                        format!("APEX ASCENSION // {}", kind.name()),
                        WeaponKind::tier_color(2),
                        4.0,
                    );
                    run.screen_shake = (run.screen_shake + 0.65).min(1.0);
                }
            }
            UpgradeKind::Passive(kind) => {
                if let Some(slot) = player.passives.iter_mut().find(|p| p.kind == kind) {
                    slot.level = (slot.level + 1).min(PassiveKind::MAX_LEVEL);
                } else {
                    player.passives.push(PassiveSlot { kind, level: 1 });
                }
                match kind {
                    PassiveKind::Overclock => {
                        player.cooldown_mult *= 0.88;
                    }
                    PassiveKind::Thrusters => {
                        player.move_speed *= 1.14;
                        player.dash_max_cooldown = (player.dash_max_cooldown * 0.88).max(1.1);
                    }
                    PassiveKind::MagnetField => {
                        player.pickup_radius *= 1.35;
                    }
                    PassiveKind::NanoArmor => {
                        player.max_hp += 25.0;
                        player.hp = (player.hp + 35.0).min(player.max_hp);
                    }
                    PassiveKind::PowerCore => {
                        player.damage_mult *= 1.18;
                    }
                }
            }
            UpgradeKind::HealBurst => {
                player.hp = (player.hp + 50.0).min(player.max_hp);
            }
        }

        sfx.send(SfxEvent::PickupSpecial);
        run.upgrade_choices.clear();
        next_state.set(GameState::Playing);
    }
}
