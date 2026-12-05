use std::collections::HashMap;
use std::f32::consts::TAU;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::components::{PassiveKind, UpgradeKind, WeaponKind};

const ICON_SIZE: u32 = 96;
const HUD_ICON_SIZE: u32 = 64;

#[derive(Resource)]
pub struct GameFonts {
    pub display_medium: Handle<Font>,
    pub display_bold: Handle<Font>,
    pub display_black: Handle<Font>,
    pub body_regular: Handle<Font>,
    pub body_semibold: Handle<Font>,
}

impl FromWorld for GameFonts {
    fn from_world(world: &mut World) -> Self {
        let mut fonts = world.resource_mut::<Assets<Font>>();
        let load = |fonts: &mut Assets<Font>, bytes: &'static [u8]| -> Handle<Font> {
            let font = Font::try_from_bytes(bytes.to_vec())
                .expect("bundled TTF font bytes must be valid");
            fonts.add(font)
        };
        Self {
            display_medium: load(&mut fonts, include_bytes!("../assets/fonts/Orbitron-Medium.ttf")),
            display_bold: load(&mut fonts, include_bytes!("../assets/fonts/Orbitron-Bold.ttf")),
            display_black: load(&mut fonts, include_bytes!("../assets/fonts/Orbitron-Black.ttf")),
            body_regular: load(&mut fonts, include_bytes!("../assets/fonts/ChakraPetch-Regular.ttf")),
            body_semibold: load(&mut fonts, include_bytes!("../assets/fonts/ChakraPetch-SemiBold.ttf")),
        }
    }
}

#[derive(Resource)]
pub struct UpgradeIcons {
    weapons: HashMap<WeaponKind, Handle<Image>>,
    passives: HashMap<PassiveKind, Handle<Image>>,
    heal_burst: Handle<Image>,
    pub hud_hp: Handle<Image>,
    pub hud_dash: Handle<Image>,
    pub hud_kills: Handle<Image>,
    pub hud_boss: Handle<Image>,
    pub hud_xp: Handle<Image>,
    pub hud_wave: Handle<Image>,
    pub menu_sky: Handle<Image>,
    pub menu_sun: Handle<Image>,
    pub menu_haze: Handle<Image>,
    pub menu_hover_glow: Handle<Image>,
    pub ui_play_icon: Handle<Image>,
    pub ui_chevron_left: Handle<Image>,
    pub ui_chevron_right: Handle<Image>,
}

impl UpgradeIcons {
    pub fn for_upgrade(&self, kind: UpgradeKind) -> Handle<Image> {
        match kind {
            UpgradeKind::Weapon(w) => self.weapons[&w].clone(),
            UpgradeKind::Passive(p) => self.passives[&p].clone(),
            UpgradeKind::HealBurst => self.heal_burst.clone(),
        }
    }

    pub fn for_weapon(&self, w: WeaponKind) -> Handle<Image> {
        self.weapons[&w].clone()
    }

    pub fn for_passive(&self, p: PassiveKind) -> Handle<Image> {
        self.passives[&p].clone()
    }
}

impl FromWorld for UpgradeIcons {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let mut add = |img: Image| images.add(img);

        let mut weapons = HashMap::new();
        weapons.insert(WeaponKind::PulseBolt, add(render_icon(WeaponKind::PulseBolt.color(), false, draw_pulse_bolt)));
        weapons.insert(WeaponKind::OrbitBlades, add(render_icon(WeaponKind::OrbitBlades.color(), false, draw_orbit_blades)));
        weapons.insert(WeaponKind::PlasmaNova, add(render_icon(WeaponKind::PlasmaNova.color(), false, draw_plasma_nova)));
        weapons.insert(WeaponKind::ArcLightning, add(render_icon(WeaponKind::ArcLightning.color(), false, draw_arc_lightning)));
        weapons.insert(WeaponKind::SeekingShards, add(render_icon(WeaponKind::SeekingShards.color(), false, draw_seeking_shards)));
        weapons.insert(WeaponKind::LaserBeam, add(render_icon(WeaponKind::LaserBeam.color(), false, draw_laser_beam)));

        let mut passives = HashMap::new();
        passives.insert(PassiveKind::Overclock, add(render_icon(PassiveKind::Overclock.color(), true, draw_overclock)));
        passives.insert(PassiveKind::Thrusters, add(render_icon(PassiveKind::Thrusters.color(), true, draw_thrusters)));
        passives.insert(PassiveKind::MagnetField, add(render_icon(PassiveKind::MagnetField.color(), true, draw_magnet)));
        passives.insert(PassiveKind::NanoArmor, add(render_icon(PassiveKind::NanoArmor.color(), true, draw_shield)));
        passives.insert(PassiveKind::PowerCore, add(render_icon(PassiveKind::PowerCore.color(), true, draw_power_core)));

        let heal_burst = add(render_icon(Color::srgb(0.22, 0.96, 0.58), true, draw_heal_cross));

        let hud_hp = add(render_glyph(HUD_ICON_SIZE, Color::srgb(0.20, 0.96, 0.58), draw_hud_hp));
        let hud_dash = add(render_glyph(HUD_ICON_SIZE, Color::srgb(0.16, 0.94, 1.0), draw_thrusters));
        let hud_kills = add(render_glyph(HUD_ICON_SIZE, Color::srgb(1.0, 0.24, 0.72), draw_hud_reticle));
        let hud_boss = add(render_glyph(HUD_ICON_SIZE, Color::srgb(1.0, 0.24, 0.34), draw_hud_boss));
        let hud_xp = add(render_glyph(HUD_ICON_SIZE, Color::srgb(0.16, 0.94, 1.0), draw_hud_gem));
        let hud_wave = add(render_glyph(HUD_ICON_SIZE, Color::srgb(0.50, 0.78, 1.0), draw_hud_wave));

        let menu_sky = add(render_menu_sky());
        let menu_sun = add(render_menu_sun());
        let menu_haze = add(render_menu_haze());
        let menu_hover_glow = add(render_menu_hover_glow());
        let ui_play_icon = add(render_play_triangle());
        let ui_chevron_left = add(render_chevron(true));
        let ui_chevron_right = add(render_chevron(false));

        Self {
            weapons,
            passives,
            heal_burst,
            hud_hp,
            hud_dash,
            hud_kills,
            hud_boss,
            hud_xp,
            hud_wave,
            menu_sky,
            menu_sun,
            menu_haze,
            menu_hover_glow,
            ui_play_icon,
            ui_chevron_left,
            ui_chevron_right,
        }
    }
}

/// Renders a 96x96 anti-aliased glowing neon vector icon using a normalized [-1, 1] SDF closure.
/// Closure returns `(primary_dist, secondary_dist)` where negative = inside shape.
/// When `circular_mask` is true (general/passive upgrades), renders as a circular medallion.
fn render_icon(accent: Color, circular_mask: bool, sdf: impl Fn(Vec2) -> (f32, f32)) -> Image {
    let s = accent.to_srgba();
    let accent_rgb = Vec3::new(s.red, s.green, s.blue);
    let bg_rgb = if circular_mask {
        Vec3::new(0.055, 0.068, 0.125)
    } else {
        Vec3::new(0.035, 0.062, 0.128)
    };

    let mut data = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    let inv = 2.0 / ICON_SIZE as f32;

    for py in 0..ICON_SIZE {
        for px in 0..ICON_SIZE {
            // Normalized [-1, 1] with +Y pointing up
            let p = Vec2::new(
                (px as f32 + 0.5) * inv - 1.0,
                1.0 - (py as f32 + 0.5) * inv,
            );

            let (d_main, d_sub) = sdf(p);

            // Soft glow + bright white-tinted neon core
            let glow_main = (-d_main.max(0.0) * 7.2).exp() * 0.76;
            let fill_main = smoothstep(0.032, -0.012, d_main);
            let hot_core = smoothstep(0.005, -0.045, d_main) * 0.58;

            let glow_sub = (-d_sub.max(0.0) * 8.5).exp() * 0.38;
            let fill_sub = smoothstep(0.03, -0.01, d_sub) * 0.58;

            let mut col = bg_rgb;
            // Subtle tactical micro-grid inside square weapon tiles
            if !circular_mask {
                let gx = ((p.x * 3.0).fract().abs() - 0.5).abs();
                let gy = ((p.y * 3.0).fract().abs() - 0.5).abs();
                let grid_line = smoothstep(0.04, 0.0, gx.min(gy)) * 0.09;
                col += accent_rgb * grid_line;
            }
            col += accent_rgb * (glow_main + glow_sub + fill_sub * 0.78);
            col = col.lerp(accent_rgb * 1.15 + Vec3::splat(0.35), fill_main);
            col += Vec3::splat(hot_core);

            // Subtle radial vignette so the icon pops nicely inside its badge box
            let vig = (1.0 - p.length_squared() * 0.22).clamp(0.68, 1.0);
            col *= vig;

            let alpha = if circular_mask {
                smoothstep(0.98, 0.91, p.length())
            } else {
                1.0
            };

            let idx = ((py * ICON_SIZE + px) * 4) as usize;
            data[idx] = (col.x.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = (col.y.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = (col.z.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 3] = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }

    Image::new(
        Extent3d {
            width: ICON_SIZE,
            height: ICON_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders a crisp transparent-background glowing vector glyph for HUD indicators.
fn render_glyph(size: u32, accent: Color, sdf: impl Fn(Vec2) -> (f32, f32)) -> Image {
    let s = accent.to_srgba();
    let accent_rgb = Vec3::new(s.red, s.green, s.blue);
    let mut data = vec![0u8; (size * size * 4) as usize];
    let inv = 2.0 / size as f32;

    for py in 0..size {
        for px in 0..size {
            let p = Vec2::new(
                (px as f32 + 0.5) * inv - 1.0,
                1.0 - (py as f32 + 0.5) * inv,
            );
            let (d_main, d_sub) = sdf(p);

            let glow_main = (-d_main.max(0.0) * 8.0).exp() * 0.65;
            let fill_main = smoothstep(0.04, -0.015, d_main);
            let hot_core = smoothstep(0.005, -0.055, d_main) * 0.52;

            let glow_sub = (-d_sub.max(0.0) * 9.5).exp() * 0.35;
            let fill_sub = smoothstep(0.04, -0.015, d_sub) * 0.62;

            let alpha = (fill_main + fill_sub * 0.85 + glow_main * 0.55 + glow_sub * 0.45).clamp(0.0, 1.0);
            let mut col = accent_rgb * (1.05 + glow_main * 0.35);
            col = col.lerp(accent_rgb * 0.95 + Vec3::splat(0.45), fill_main * 0.7);
            col += Vec3::splat(hot_core);

            let idx = ((py * size + px) * 4) as usize;
            data[idx] = (col.x.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = (col.y.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = (col.z.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }

    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders the 3D Main Menu sky gradient (#05031A -> #120733 @ 40% -> #2B0B4A @ 59%+) with crisp stars.
fn render_menu_sky() -> Image {
    let w = 640u32;
    let h = 360u32;
    let mut data = vec![0u8; (w * h * 4) as usize];

    let c_top = Vec3::new(0x05 as f32 / 255.0, 0x03 as f32 / 255.0, 0x1A as f32 / 255.0);
    let c_mid = Vec3::new(0x12 as f32 / 255.0, 0x07 as f32 / 255.0, 0x33 as f32 / 255.0);
    let c_hor = Vec3::new(0x2B as f32 / 255.0, 0x0B as f32 / 255.0, 0x4A as f32 / 255.0);
    let c_star = Vec3::new(0xCF as f32 / 255.0, 0xC9 as f32 / 255.0, 1.0);

    // Exact 12 star coordinates from main-menu.html (1920x1080 space)
    let stars: [(f32, f32, f32, f32); 12] = [
        (210.0 / 1920.0, 80.0 / 1080.0, 1.8, 0.75),
        (480.0 / 1920.0, 40.0 / 1080.0, 1.3, 0.55),
        (760.0 / 1920.0, 120.0 / 1080.0, 1.8, 0.65),
        (1040.0 / 1920.0, 60.0 / 1080.0, 1.3, 0.65),
        (1210.0 / 1920.0, 150.0 / 1080.0, 2.2, 0.55),
        (1500.0 / 1920.0, 70.0 / 1080.0, 1.8, 0.85),
        (1760.0 / 1920.0, 130.0 / 1080.0, 1.3, 0.65),
        (1860.0 / 1920.0, 40.0 / 1080.0, 1.8, 0.55),
        (1650.0 / 1920.0, 260.0 / 1080.0, 1.3, 0.55),
        (1110.0 / 1920.0, 300.0 / 1080.0, 1.3, 0.45),
        (940.0 / 1920.0, 220.0 / 1080.0, 1.8, 0.55),
        (1380.0 / 1920.0, 210.0 / 1080.0, 1.3, 0.65),
    ];

    for py in 0..h {
        let v = (py as f32 + 0.5) / h as f32;
        let base = if v < 0.40 {
            c_top.lerp(c_mid, v / 0.40)
        } else if v < 0.59 {
            c_mid.lerp(c_hor, (v - 0.40) / 0.19)
        } else {
            c_hor
        };

        for px in 0..w {
            let u = (px as f32 + 0.5) / w as f32;
            let mut col = base;
            if v < 0.56 {
                for &(su, sv, rad_px, opacity) in &stars {
                    let dx = (u - su) * w as f32;
                    let dy = (v - sv) * h as f32;
                    let d = (dx * dx + dy * dy).sqrt();
                    let r = rad_px * 0.55;
                    if d < r + 1.2 {
                        let a = smoothstep(r + 0.9, r * 0.25, d) * opacity;
                        col = col.lerp(c_star, a);
                    }
                }
            }
            let idx = ((py * w + px) * 4) as usize;
            data[idx] = (col.x.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = (col.y.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = (col.z.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 3] = 255;
        }
    }

    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders the synthwave striped gradient sun (#FFE66B -> #FF8A3D @ 48% -> #FF2BD6) with transparent cut-out bands.
fn render_menu_sun() -> Image {
    let size = 512u32;
    let mut data = vec![0u8; (size * size * 4) as usize];

    let c_top = Vec3::new(1.0, 0xE6 as f32 / 255.0, 0x6B as f32 / 255.0);
    let c_mid = Vec3::new(1.0, 0x8A as f32 / 255.0, 0x3D as f32 / 255.0);
    let c_bot = Vec3::new(1.0, 0x2B as f32 / 255.0, 0xD6 as f32 / 255.0);

    // Exact scanline stripe positions/heights relative to the 480px sun disc (top=230)
    let stripes: [(f32, f32); 4] = [
        ((508.0 - 230.0) / 480.0, 5.0 / 480.0),
        ((540.0 - 230.0) / 480.0, 8.0 / 480.0),
        ((572.0 - 230.0) / 480.0, 11.0 / 480.0),
        ((604.0 - 230.0) / 480.0, 15.0 / 480.0),
    ];

    let disc_r = 0.94_f32;
    let inv = 2.0 / size as f32;

    for py in 0..size {
        // v_disc in [0, 1] from top edge of disc to bottom edge of disc
        let y_norm = (py as f32 + 0.5) * inv - 1.0; // -1 top, +1 bottom
        let t = ((y_norm / disc_r) * 0.5 + 0.5).clamp(0.0, 1.0);
        let col = if t < 0.48 {
            c_top.lerp(c_mid, t / 0.48)
        } else {
            c_mid.lerp(c_bot, (t - 0.48) / 0.52)
        };

        // Cut-out scanline mask
        let mut stripe_mask = 1.0_f32;
        for &(st, sh) in &stripes {
            let center = st + sh * 0.5;
            let dist_from_band = (t - center).abs() - sh * 0.5;
            let keep = smoothstep(-0.0025, 0.0025, dist_from_band);
            stripe_mask = stripe_mask.min(keep);
        }

        for px in 0..size {
            let x_norm = (px as f32 + 0.5) * inv - 1.0;
            let dist = (x_norm * x_norm + y_norm * y_norm).sqrt();
            let disc_alpha = smoothstep(disc_r + 0.008, disc_r - 0.008, dist);
            let alpha = (disc_alpha * stripe_mask).clamp(0.0, 1.0);

            let idx = ((py * size + px) * 4) as usize;
            data[idx] = (col.x.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = (col.y.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = (col.z.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }

    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders a vertical horizon haze fade (#2B0B4A -> transparent) to soften the distant floor grid.
fn render_menu_haze() -> Image {
    let w = 16u32;
    let h = 256u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for py in 0..h {
        let v = (py as f32 + 0.5) / h as f32;
        let alpha = (1.0 - v).clamp(0.0, 1.0).powf(1.65);
        for px in 0..w {
            let idx = ((py * w + px) * 4) as usize;
            data[idx] = 0x2B;
            data[idx + 1] = 0x0B;
            data[idx + 2] = 0x4A;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders the soft cyan (#22F0FF) radial hover glow sitting on the floor beneath the hero ship.
fn render_menu_hover_glow() -> Image {
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let inv = 2.0 / size as f32;
    for py in 0..size {
        let y = (py as f32 + 0.5) * inv - 1.0;
        for px in 0..size {
            let x = (px as f32 + 0.5) * inv - 1.0;
            let r = (x * x + y * y).sqrt();
            let falloff = (1.0 - r).clamp(0.0, 1.0).powf(2.0);
            let alpha = (falloff * 0.62).clamp(0.0, 1.0);
            let idx = ((py * size + px) * 4) as usize;
            data[idx] = 0x22;
            data[idx + 1] = 0xF0;
            data[idx + 2] = 0xFF;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders a crisp anti-aliased #07041A play triangle for the primary Start Run button.
fn render_play_triangle() -> Image {
    let size = 48u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let inv = 2.0 / size as f32;
    for py in 0..size {
        for px in 0..size {
            let p = Vec2::new(
                (px as f32 + 0.5) * inv - 1.0,
                1.0 - (py as f32 + 0.5) * inv,
            );
            let d = sd_triangle(
                p,
                Vec2::new(-0.72, 0.80),
                Vec2::new(-0.72, -0.80),
                Vec2::new(0.80, 0.0),
            );
            let alpha = smoothstep(0.04, -0.02, d);
            let idx = ((py * size + px) * 4) as usize;
            data[idx] = 0x07;
            data[idx + 1] = 0x04;
            data[idx + 2] = 0x1A;
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Renders crisp anti-aliased cyan left/right chevron arrows for the Main Menu model carousel.
fn render_chevron(left: bool) -> Image {
    let size = 48u32;
    let sign = if left { 1.0_f32 } else { -1.0_f32 };
    render_glyph(size, Color::srgb(0.133, 0.941, 1.0), move |p| {
        let tip = Vec2::new(-0.34 * sign, 0.0);
        let top = Vec2::new(0.32 * sign, 0.58);
        let bot = Vec2::new(0.32 * sign, -0.58);
        let d = sd_capsule(p, top, tip, 0.10).min(sd_capsule(p, tip, bot, 0.10));
        (d, 10.0)
    })
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sd_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = (pa.dot(ba) / ba.dot(ba).max(1e-6)).clamp(0.0, 1.0);
    (pa - ba * h).length()
}

fn sd_capsule(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    sd_segment(p, a, b) - r
}

fn sd_ring(p: Vec2, center: Vec2, radius: f32, thickness: f32) -> f32 {
    ((p - center).length() - radius).abs() - thickness
}

fn sd_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> f32 {
    let e0 = b - a;
    let e1 = c - b;
    let e2 = a - c;
    let v0 = p - a;
    let v1 = p - b;
    let v2 = p - c;
    let pq0 = v0 - e0 * (v0.dot(e0) / e0.dot(e0)).clamp(0.0, 1.0);
    let pq1 = v1 - e1 * (v1.dot(e1) / e1.dot(e1)).clamp(0.0, 1.0);
    let pq2 = v2 - e2 * (v2.dot(e2) / e2.dot(e2)).clamp(0.0, 1.0);
    let s = (e0.x * e2.y - e0.y * e2.x).signum();
    let d0 = Vec2::new(pq0.dot(pq0), s * (v0.x * e0.y - v0.y * e0.x));
    let d1 = Vec2::new(pq1.dot(pq1), s * (v1.x * e1.y - v1.y * e1.x));
    let d2 = Vec2::new(pq2.dot(pq2), s * (v2.x * e2.y - v2.y * e2.x));
    let d = d0.min(d1).min(d2);
    -d.x.sqrt() * d.y.signum()
}

fn sd_box(p: Vec2, half: Vec2) -> f32 {
    let q = p.abs() - half;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0)
}

// --- WEAPON ICONS ---

fn draw_pulse_bolt(p: Vec2) -> (f32, f32) {
    // 3 staggered glowing neon plasma capsules streaking diagonally
    let b1 = sd_capsule(p, Vec2::new(-0.55, -0.45), Vec2::new(0.45, 0.55), 0.11);
    let b2 = sd_capsule(p, Vec2::new(-0.62, 0.12), Vec2::new(-0.08, 0.66), 0.085);
    let b3 = sd_capsule(p, Vec2::new(0.05, -0.66), Vec2::new(0.62, -0.09), 0.085);
    let main = b1.min(b2).min(b3);
    let trail = sd_capsule(p, Vec2::new(-0.75, -0.65), Vec2::new(-0.35, -0.25), 0.04);
    (main, trail)
}

fn draw_orbit_blades(p: Vec2) -> (f32, f32) {
    // Orbit ring + 3 razor-sharp spinning triangles
    let ring = sd_ring(p, Vec2::ZERO, 0.54, 0.035);
    let center = p.length() - 0.11;
    let mut blades = 10.0_f32;
    for i in 0..3 {
        let a = (i as f32 / 3.0) * TAU + 0.5;
        let c = Vec2::new(a.cos(), a.sin()) * 0.54;
        let dir = Vec2::new(-a.sin(), a.cos());
        let rad = Vec2::new(a.cos(), a.sin());
        let tip = c + dir * 0.25;
        let left = c - dir * 0.14 + rad * 0.14;
        let right = c - dir * 0.14 - rad * 0.14;
        blades = blades.min(sd_triangle(p, tip, left, right));
    }
    (blades, ring.min(center))
}

fn draw_plasma_nova(p: Vec2) -> (f32, f32) {
    // Concentric expanding neon shockwave rings
    let r_outer = sd_ring(p, Vec2::ZERO, 0.68, 0.055);
    let r_mid = sd_ring(p, Vec2::ZERO, 0.42, 0.045);
    let core = p.length() - 0.16;
    (r_outer.min(core), r_mid)
}

fn draw_arc_lightning(p: Vec2) -> (f32, f32) {
    // Sharp jagged zig-zag bolt
    let pts = [
        Vec2::new(0.35, 0.76),
        Vec2::new(-0.28, 0.10),
        Vec2::new(0.18, 0.04),
        Vec2::new(-0.36, -0.76),
    ];
    let mut bolt = 10.0_f32;
    for seg in pts.windows(2) {
        bolt = bolt.min(sd_capsule(p, seg[0], seg[1], 0.085));
    }
    // Small secondary arc spark
    let spark = sd_capsule(p, Vec2::new(0.18, 0.04), Vec2::new(0.56, -0.22), 0.035);
    (bolt, spark)
}

fn draw_seeking_shards(p: Vec2) -> (f32, f32) {
    // Homing cone/dart missile + curving thrust trail
    let nose = Vec2::new(0.58, 0.58);
    let wing_l = Vec2::new(-0.18, 0.24);
    let wing_r = Vec2::new(0.24, -0.18);
    let missile = sd_triangle(p, nose, wing_l, wing_r);

    // Sweeping arc trail behind the missile
    let t1 = sd_capsule(p, Vec2::new(-0.68, -0.25), Vec2::new(-0.32, -0.52), 0.045);
    let t2 = sd_capsule(p, Vec2::new(-0.32, -0.52), Vec2::new(0.05, -0.05), 0.05);
    (missile, t1.min(t2))
}

fn draw_laser_beam(p: Vec2) -> (f32, f32) {
    // Central prism diamond + piercing crossing laser beams
    let diamond = (p.x.abs() + p.y.abs()) * 0.707 - 0.24;
    let beam_h = sd_capsule(p, Vec2::new(-0.82, 0.0), Vec2::new(0.82, 0.0), 0.065);
    let beam_v = sd_capsule(p, Vec2::new(0.0, -0.82), Vec2::new(0.0, 0.82), 0.055);
    let main = beam_h.min(diamond);
    (main, beam_v)
}

// --- PASSIVE & HEAL ICONS ---

fn draw_overclock(p: Vec2) -> (f32, f32) {
    // Clock dial + speed hands
    let ring = sd_ring(p, Vec2::ZERO, 0.62, 0.055);
    let h1 = sd_capsule(p, Vec2::ZERO, Vec2::new(0.0, 0.42), 0.055);
    let h2 = sd_capsule(p, Vec2::ZERO, Vec2::new(0.36, 0.14), 0.05);
    (ring.min(h1).min(h2), sd_ring(p, Vec2::ZERO, 0.20, 0.025))
}

fn draw_thrusters(p: Vec2) -> (f32, f32) {
    // Stacked upward speed chevrons
    let c1 = sd_capsule(p, Vec2::new(-0.46, 0.08), Vec2::new(0.0, 0.56), 0.075)
        .min(sd_capsule(p, Vec2::new(0.46, 0.08), Vec2::new(0.0, 0.56), 0.075));
    let c2 = sd_capsule(p, Vec2::new(-0.46, -0.44), Vec2::new(0.0, 0.04), 0.075)
        .min(sd_capsule(p, Vec2::new(0.46, -0.44), Vec2::new(0.0, 0.04), 0.075));
    (c1, c2)
}

fn draw_magnet(p: Vec2) -> (f32, f32) {
    // Classic U-shaped magnet
    let arc_p = Vec2::new(p.x, p.y.min(0.0));
    let u_bottom = if p.y <= 0.0 {
        sd_ring(arc_p, Vec2::ZERO, 0.42, 0.10)
    } else {
        10.0
    };
    let arm_l = sd_capsule(p, Vec2::new(-0.42, 0.0), Vec2::new(-0.42, 0.52), 0.10);
    let arm_r = sd_capsule(p, Vec2::new(0.42, 0.0), Vec2::new(0.42, 0.52), 0.10);
    let main = u_bottom.min(arm_l).min(arm_r);
    let field = sd_capsule(p, Vec2::new(-0.22, 0.66), Vec2::new(0.22, 0.66), 0.035);
    (main, field)
}

fn draw_shield(p: Vec2) -> (f32, f32) {
    // Neon hex/kite shield outline + inner core
    let pts = [
        Vec2::new(0.0, 0.72),
        Vec2::new(0.56, 0.42),
        Vec2::new(0.48, -0.22),
        Vec2::new(0.0, -0.72),
        Vec2::new(-0.48, -0.22),
        Vec2::new(-0.56, 0.42),
    ];
    let mut outline = 10.0_f32;
    for i in 0..pts.len() {
        outline = outline.min(sd_capsule(p, pts[i], pts[(i + 1) % pts.len()], 0.055));
    }
    let inner = sd_box(p, Vec2::new(0.22, 0.06)).min(sd_box(p, Vec2::new(0.06, 0.22)));
    (outline, inner)
}

fn draw_power_core(p: Vec2) -> (f32, f32) {
    // Glowing diamond energy core with outer ring
    let outer_diamond = (p.x.abs() + p.y.abs()) * 0.707 - 0.52;
    let inner_cut = (p.x.abs() + p.y.abs()) * 0.707 - 0.34;
    let frame = outer_diamond.max(-inner_cut);
    let core = p.length() - 0.18;
    (frame.min(core), sd_ring(p, Vec2::ZERO, 0.68, 0.03))
}

fn draw_heal_cross(p: Vec2) -> (f32, f32) {
    // Bold glowing medical plus/cross
    let cross = sd_box(p, Vec2::new(0.56, 0.17)).min(sd_box(p, Vec2::new(0.17, 0.56)));
    let ring = sd_ring(p, Vec2::ZERO, 0.72, 0.035);
    (cross, ring)
}

// --- HUD MINI-GLYPHS ---

fn draw_hud_hp(p: Vec2) -> (f32, f32) {
    // Crisp medical cross inside a shield diamond
    let cross = sd_box(p, Vec2::new(0.34, 0.11)).min(sd_box(p, Vec2::new(0.11, 0.34)));
    let pts = [
        Vec2::new(0.0, 0.74),
        Vec2::new(0.62, 0.42),
        Vec2::new(0.50, -0.22),
        Vec2::new(0.0, -0.74),
        Vec2::new(-0.50, -0.22),
        Vec2::new(-0.62, 0.42),
    ];
    let mut outline = 10.0_f32;
    for i in 0..pts.len() {
        outline = outline.min(sd_capsule(p, pts[i], pts[(i + 1) % pts.len()], 0.055));
    }
    (cross, outline)
}

fn draw_hud_reticle(p: Vec2) -> (f32, f32) {
    // Tactical target reticle for kill counter
    let ring = sd_ring(p, Vec2::ZERO, 0.52, 0.055);
    let dot = p.length() - 0.12;
    let tick_h = sd_capsule(Vec2::new(p.x.abs(), p.y), Vec2::new(0.36, 0.0), Vec2::new(0.76, 0.0), 0.05);
    let tick_v = sd_capsule(Vec2::new(p.x, p.y.abs()), Vec2::new(0.0, 0.36), Vec2::new(0.0, 0.76), 0.05);
    (ring.min(dot), tick_h.min(tick_v))
}

fn draw_hud_boss(p: Vec2) -> (f32, f32) {
    // Hazard diamond + central core + dual orbital spikes for Dreadnought boss bar
    let outer = ((p.x.abs() + p.y.abs()) * 0.707 - 0.62).abs() - 0.055;
    let core = p.length() - 0.22;
    let ring = sd_ring(p, Vec2::ZERO, 0.72, 0.035);
    (outer.min(core), ring)
}

fn draw_hud_gem(p: Vec2) -> (f32, f32) {
    // Glowing octahedron XP crystal
    let d_outer = (p.x.abs() * 1.15 + p.y.abs() * 0.85) - 0.62;
    let edge = d_outer.abs() - 0.05;
    let facet = sd_capsule(p, Vec2::new(-0.50, 0.0), Vec2::new(0.50, 0.0), 0.035)
        .min(sd_capsule(p, Vec2::new(0.0, -0.68), Vec2::new(0.0, 0.68), 0.035));
    (edge, facet)
}

fn draw_hud_wave(p: Vec2) -> (f32, f32) {
    // Concentric radar / wave pulse arcs
    let r1 = sd_ring(p, Vec2::new(0.0, -0.25), 0.28, 0.055);
    let r2 = sd_ring(p, Vec2::new(0.0, -0.25), 0.56, 0.055);
    let r3 = sd_ring(p, Vec2::new(0.0, -0.25), 0.84, 0.055);
    let clip = (-p.y - 0.25).max(p.x.abs() - (p.y + 0.55) * 1.15);
    let arcs = r1.min(r2).min(r3).max(clip);
    let base = (p - Vec2::new(0.0, -0.25)).length() - 0.11;
    (arcs.min(base), 10.0)
}
