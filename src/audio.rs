use std::f32::consts::TAU;
use bevy::audio::Volume;
use bevy::prelude::*;
use crate::components::SfxEvent;

#[derive(Resource)]
pub struct SoundBank {
    pub pulse_fire: Handle<AudioSource>,
    pub shard_fire: Handle<AudioSource>,
    pub lightning: Handle<AudioSource>,
    pub nova_boom: Handle<AudioSource>,
    pub laser_fire: Handle<AudioSource>,
    pub enemy_hit: Handle<AudioSource>,
    pub enemy_die: Handle<AudioSource>,
    pub xp_pickup: Handle<AudioSource>,
    pub level_up: Handle<AudioSource>,
    pub player_hurt: Handle<AudioSource>,
    pub dash: Handle<AudioSource>,
    pub boss_spawn: Handle<AudioSource>,
    pub pickup_special: Handle<AudioSource>,
    pub ui_focus: Handle<AudioSource>,
    pub ui_confirm: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub struct SfxRateLimiter {
    pub hit_cooldown: f32,
    pub die_cooldown: f32,
    pub xp_cooldown: f32,
}

impl FromWorld for SoundBank {
    fn from_world(world: &mut World) -> Self {
        let mut audio_assets = world.resource_mut::<Assets<AudioSource>>();
        let make = |audio_assets: &mut Assets<AudioSource>, samples: &[f32]| -> Handle<AudioSource> {
            let wav = encode_wav_mono(samples, 22050);
            audio_assets.add(AudioSource {
                bytes: wav.into(),
            })
        };

        Self {
            pulse_fire: make(&mut audio_assets, &synth_sweep(0.085, 880.0, 260.0, Wave::Square, 0.25)),
            shard_fire: make(&mut audio_assets, &synth_sweep(0.14, 340.0, 780.0, Wave::Saw, 0.24)),
            lightning: make(&mut audio_assets, &synth_lightning(0.18)),
            nova_boom: make(&mut audio_assets, &synth_sweep(0.32, 190.0, 42.0, Wave::Sine, 0.42)),
            laser_fire: make(&mut audio_assets, &synth_sweep(0.24, 520.0, 680.0, Wave::Saw, 0.22)),
            enemy_hit: make(&mut audio_assets, &synth_sweep(0.045, 420.0, 180.0, Wave::Triangle, 0.2)),
            enemy_die: make(&mut audio_assets, &synth_pop(0.12)),
            xp_pickup: make(&mut audio_assets, &synth_chime(0.095, 660.0)),
            level_up: make(&mut audio_assets, &synth_arpeggio(&[440.0, 554.37, 659.25, 880.0], 0.085)),
            player_hurt: make(&mut audio_assets, &synth_sweep(0.22, 170.0, 55.0, Wave::Saw, 0.45)),
            dash: make(&mut audio_assets, &synth_sweep(0.14, 240.0, 920.0, Wave::Sine, 0.28)),
            boss_spawn: make(&mut audio_assets, &synth_boss_horn(0.65)),
            pickup_special: make(&mut audio_assets, &synth_arpeggio(&[523.25, 659.25, 783.99, 1046.5], 0.07)),
            ui_focus: make(&mut audio_assets, &synth_sweep(0.048, 620.0, 880.0, Wave::Triangle, 0.20)),
            ui_confirm: make(&mut audio_assets, &synth_arpeggio(&[587.33, 880.0, 1174.66], 0.055)),
        }
    }
}

pub fn play_sfx_system(
    mut commands: Commands,
    time: Res<Time>,
    mut limiter: ResMut<SfxRateLimiter>,
    mut events: EventReader<SfxEvent>,
    bank: Res<SoundBank>,
) {
    let dt = time.delta_secs();
    limiter.hit_cooldown = (limiter.hit_cooldown - dt).max(0.0);
    limiter.die_cooldown = (limiter.die_cooldown - dt).max(0.0);
    limiter.xp_cooldown = (limiter.xp_cooldown - dt).max(0.0);

    for ev in events.read() {
        match *ev {
            SfxEvent::PulseFire => {
                spawn_sound(&mut commands, bank.pulse_fire.clone(), 0.22, 1.0);
            }
            SfxEvent::ShardFire => {
                spawn_sound(&mut commands, bank.shard_fire.clone(), 0.24, 1.0);
            }
            SfxEvent::Lightning => {
                spawn_sound(&mut commands, bank.lightning.clone(), 0.26, 1.0);
            }
            SfxEvent::NovaBoom => {
                spawn_sound(&mut commands, bank.nova_boom.clone(), 0.38, 1.0);
            }
            SfxEvent::LaserFire => {
                spawn_sound(&mut commands, bank.laser_fire.clone(), 0.24, 1.0);
            }
            SfxEvent::EnemyHit => {
                if limiter.hit_cooldown <= 0.0 {
                    limiter.hit_cooldown = 0.045;
                    spawn_sound(&mut commands, bank.enemy_hit.clone(), 0.16, 1.0);
                }
            }
            SfxEvent::EnemyDie => {
                if limiter.die_cooldown <= 0.0 {
                    limiter.die_cooldown = 0.05;
                    spawn_sound(&mut commands, bank.enemy_die.clone(), 0.25, 1.0);
                }
            }
            SfxEvent::XpPickup { combo } => {
                if limiter.xp_cooldown <= 0.0 {
                    limiter.xp_cooldown = 0.035;
                    let pitch = 1.0 + (combo.min(18) as f32) * 0.045;
                    spawn_sound(&mut commands, bank.xp_pickup.clone(), 0.22, pitch);
                }
            }
            SfxEvent::LevelUp => {
                spawn_sound(&mut commands, bank.level_up.clone(), 0.42, 1.0);
            }
            SfxEvent::PlayerHurt => {
                spawn_sound(&mut commands, bank.player_hurt.clone(), 0.45, 1.0);
            }
            SfxEvent::Dash => {
                spawn_sound(&mut commands, bank.dash.clone(), 0.30, 1.0);
            }
            SfxEvent::BossSpawn => {
                spawn_sound(&mut commands, bank.boss_spawn.clone(), 0.50, 1.0);
            }
            SfxEvent::PickupSpecial => {
                spawn_sound(&mut commands, bank.pickup_special.clone(), 0.40, 1.0);
            }
            SfxEvent::UiFocus => {
                spawn_sound(&mut commands, bank.ui_focus.clone(), 0.28, 1.0);
            }
            SfxEvent::UiConfirm => {
                spawn_sound(&mut commands, bank.ui_confirm.clone(), 0.36, 1.0);
            }
        }
    }
}

fn spawn_sound(commands: &mut Commands, source: Handle<AudioSource>, volume: f32, speed: f32) {
    commands.spawn((
        AudioPlayer(source),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::new(volume))
            .with_speed(speed),
    ));
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Saw,
    Triangle,
}

fn osc(phase: f32, wave: Wave) -> f32 {
    let p = phase.rem_euclid(1.0);
    match wave {
        Wave::Sine => (p * TAU).sin(),
        Wave::Square => if p < 0.5 { 1.0 } else { -1.0 },
        Wave::Saw => 2.0 * p - 1.0,
        Wave::Triangle => 4.0 * (p - 0.5).abs() - 1.0,
    }
}

fn synth_sweep(dur: f32, f0: f32, f1: f32, wave: Wave, gain: f32) -> Vec<f32> {
    let sr = 22050.0;
    let n = (dur * sr) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += freq / sr;
        let env = (1.0 - t).powf(1.5) * (t * 25.0).min(1.0);
        out.push(osc(phase, wave) * env * gain);
    }
    out
}

fn synth_pop(dur: f32) -> Vec<f32> {
    let sr = 22050.0;
    let n = (dur * sr) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0;
    let mut seed: u32 = 0x1234_5678;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let freq = 280.0 * (1.0 - t * 0.75);
        phase += freq / sr;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let env = (1.0 - t).powf(2.0);
        out.push((osc(phase, Wave::Triangle) * 0.65 + noise * 0.35) * env * 0.35);
    }
    out
}

fn synth_lightning(dur: f32) -> Vec<f32> {
    let sr = 22050.0;
    let n = (dur * sr) as usize;
    let mut out = Vec::with_capacity(n);
    let mut seed: u32 = 0x9E37_79B9;
    let mut phase = 0.0;
    for i in 0..n {
        let t = i as f32 / n as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        phase += (1200.0 - t * 900.0) / sr;
        let env = (1.0 - t).powf(1.8);
        out.push((noise * 0.65 + osc(phase, Wave::Square) * 0.35) * env * 0.32);
    }
    out
}

fn synth_chime(dur: f32, freq: f32) -> Vec<f32> {
    let sr = 22050.0;
    let n = (dur * sr) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sr;
        let env = (1.0 - i as f32 / n as f32).powf(1.8);
        let s = (t * freq * TAU).sin() * 0.65 + (t * freq * 1.5 * TAU).sin() * 0.35;
        out.push(s * env * 0.3);
    }
    out
}

fn synth_arpeggio(notes: &[f32], note_dur: f32) -> Vec<f32> {
    let sr = 22050.0;
    let mut out = Vec::new();
    for &freq in notes {
        let n = (note_dur * sr) as usize;
        for i in 0..n {
            let t = i as f32 / sr;
            let frac = i as f32 / n as f32;
            let env = (1.0 - frac * 0.7) * (frac * 20.0).min(1.0);
            let s = (t * freq * TAU).sin() * 0.6 + (t * freq * 2.0 * TAU).sin() * 0.25;
            out.push(s * env * 0.34);
        }
    }
    out
}

fn synth_boss_horn(dur: f32) -> Vec<f32> {
    let sr = 22050.0;
    let n = (dur * sr) as usize;
    let mut out = Vec::with_capacity(n);
    let mut p1 = 0.0;
    let mut p2 = 0.0;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let f = 110.0 - t * 32.0;
        p1 += f / sr;
        p2 += (f * 1.008) / sr;
        let env = (t * 10.0).min(1.0) * (1.0 - t).powf(0.8);
        out.push((osc(p1, Wave::Saw) * 0.5 + osc(p2, Wave::Square) * 0.5) * env * 0.36);
    }
    out
}

fn encode_wav_mono(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let pcm = (clamped * 32767.0) as i16;
        buf.extend_from_slice(&pcm.to_le_bytes());
    }
    buf
}
