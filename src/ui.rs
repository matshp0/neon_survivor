use bevy::app::AppExit;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::components::*;
use crate::icons::{GameFonts, UpgradeIcons};

// ===========================================================================
// TOKYO-GRID TACTICAL NEON DESIGN SYSTEM TOKENS
// Harmonized with the 3D Tokyo-Night slate arena (0.086, 0.094, 0.145)
// ===========================================================================
mod theme {
    use bevy::prelude::Color;

    // Scrims & glass surfaces
    pub const SCRIM_MODAL: Color = Color::srgba(0.022, 0.028, 0.062, 0.80);

    // Main Menu SPEC.md exact tokens
    pub const MENU_ACCENT: Color = Color::srgb(0.133, 0.941, 1.0); // #22F0FF
    pub const MENU_INK: Color = Color::srgb(0.027, 0.016, 0.102); // #07041A
    pub const MENU_TEXT_STRONG: Color = Color::srgb(0.965, 0.957, 1.0); // #F6F4FF
    pub const MENU_TEXT: Color = Color::srgb(0.914, 0.902, 1.0); // #E9E6FF
    pub const MENU_TEXT_DIM: Color = Color::srgb(0.612, 0.588, 0.800); // #9C96CC
    pub const MENU_BOSS: Color = Color::srgb(1.0, 0.420, 0.890); // #FF6BE3
    pub const MENU_MAGENTA_OFFSET: Color = Color::srgba(1.0, 0.169, 0.839, 0.55); // #FF2BD6 @ 55%
    pub const MENU_PANEL: Color = Color::srgba(0.035, 0.020, 0.118, 0.82); // #09051E @ 82%
    pub const MENU_BTN_SECONDARY: Color = Color::srgba(0.047, 0.031, 0.141, 0.72); // #0C0824 @ 72%
    pub const MENU_STROKE_SOFT: Color = Color::srgba(0.725, 0.702, 0.890, 0.30); // #B9B3E3 @ 30%

    pub const SURFACE_PANEL: Color = Color::srgba(0.055, 0.070, 0.128, 0.90);
    pub const SURFACE_PANEL_SOLID: Color = Color::srgba(0.060, 0.078, 0.142, 0.96);
    pub const SURFACE_ELEVATED: Color = Color::srgba(0.088, 0.112, 0.195, 0.95);
    pub const SURFACE_DEEP: Color = Color::srgba(0.032, 0.042, 0.082, 0.95);

    // Structural borders
    pub const BORDER_SUBTLE: Color = Color::srgba(0.32, 0.56, 0.92, 0.26);
    pub const BORDER_MEDIUM: Color = Color::srgba(0.36, 0.64, 0.98, 0.42);

    // Semantic neon accents
    pub const CYAN: Color = Color::srgb(0.14, 0.94, 1.0);
    pub const CYAN_BRIGHT: Color = Color::srgb(0.68, 0.99, 1.0);

    pub const MAGENTA: Color = Color::srgb(1.0, 0.22, 0.72);
    pub const EMERALD: Color = Color::srgb(0.18, 0.96, 0.58);
    pub const AMBER: Color = Color::srgb(1.0, 0.78, 0.22);
    pub const CRIMSON: Color = Color::srgb(1.0, 0.20, 0.34);
    pub const CRIMSON_BRIGHT: Color = Color::srgb(1.0, 0.48, 0.56);

    // Typography
    pub const TEXT_PRIMARY: Color = Color::srgb(0.95, 0.98, 1.0);
    pub const TEXT_SECONDARY: Color = Color::srgb(0.68, 0.80, 0.95);
    pub const TEXT_MUTED: Color = Color::srgb(0.46, 0.58, 0.76);
    pub const TEXT_ON_NEON: Color = Color::srgb(0.015, 0.050, 0.095);

    pub fn with_alpha(c: Color, alpha: f32) -> Color {
        let s = c.to_srgba();
        Color::srgba(s.red, s.green, s.blue, alpha)
    }

    pub fn darken(c: Color, factor: f32, alpha: f32) -> Color {
        let s = c.to_srgba();
        Color::srgba(s.red * factor, s.green * factor, s.blue * factor, alpha)
    }
}

// ===========================================================================
// MARKER COMPONENTS & RESOURCES
// ===========================================================================
#[derive(Component)]
pub struct TitleScreenRoot;

#[derive(Component)]
pub struct ShipGalleryRoot;

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct LevelUpRoot;

#[derive(Component)]
pub struct PauseRoot;

#[derive(Component)]
pub struct GameOverRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudText {
    Timer,
    NextBoss,
    Level,
    XpPct,
    Wave,
    XpCombo,
    Kills,
    BossCount,
    BossName,
    BossPct,
    Banner,
    HpValue,
    DashStatus,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudWidget {
    XpBarFill,
    HpBarFill,
    HpBarTrack,
    VitalsCard,
    DashBarFill,
    DashBarTrack,
    BossBarContainer,
    BossBarFill,
    BannerContainer,
    BannerAccentRail,
    XpComboChip,
    BossCountChip,
}

#[derive(Component, Default)]
pub struct LoadoutDock {
    weapons: Vec<(WeaponKind, u32)>,
    passives: Vec<(PassiveKind, u32)>,
}

#[derive(Component)]
pub struct StartButton;

#[derive(Component)]
pub struct ResumeButton;

#[derive(Component)]
pub struct RestartButton;

#[derive(Component)]
pub struct TitleButton;

#[derive(Component, Clone, Copy)]
pub struct TitleMenuButton {
    pub action: TitleMenuFocus,
}

#[derive(Component)]
pub struct TitleQuitLabel;

#[derive(Component, Clone, Copy)]
pub struct ShipScrollButton {
    pub dir: i32,
}

#[derive(Component, Clone, Copy)]
pub struct TitleShipDot {
    pub kind: PlayerShipKind,
}

#[derive(Component)]
pub struct TitleShipNameText;

#[derive(Component)]
pub struct TitleShipCarouselBar;

#[derive(Component, Clone, Copy)]
pub struct GalleryShipTab {
    pub kind: PlayerShipKind,
}

#[derive(Component)]
pub struct GalleryShipNameText;

#[derive(Component)]
pub struct GalleryShipDescText;

#[derive(Component)]
pub struct GalleryShipIndexText;

#[derive(Component, Clone, Copy)]
pub struct MenuButtonStyle {
    pub normal_bg: Color,
    pub hover_bg: Color,
    pub pressed_bg: Color,
    pub normal_border: Color,
    pub hover_border: Color,
    pub normal_shadow: Color,
    pub hover_shadow: Color,
}

#[derive(Component, Clone, Copy)]
pub struct PulseGlow {
    pub color: Color,
    pub min_blur: f32,
    pub max_blur: f32,
    pub min_alpha: f32,
    pub max_alpha: f32,
    pub speed: f32,
}

#[derive(Component)]
pub struct UpgradeCardButton {
    pub index: usize,
    pub normal_bg: Color,
    pub hover_bg: Color,
    pub normal_border: Color,
    pub hover_border: Color,
    pub normal_shadow: Color,
    pub hover_shadow: Color,
}

#[derive(Component)]
pub struct NewWeaponCardPulse {
    pub color: Color,
}

#[derive(Resource, Default)]
pub struct LevelUpSelection {
    pub focused: Option<usize>,
}

pub fn despawn_ui_root<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for ent in q.iter() {
        commands.entity(ent).despawn_recursive();
    }
}

// ===========================================================================
// SHARED UI BUILDING BLOCKS
// ===========================================================================

fn card_shadow(color: Color, blur: f32, spread: f32, y_offset: f32) -> BoxShadow {
    BoxShadow {
        color,
        x_offset: Val::Px(0.0),
        y_offset: Val::Px(y_offset),
        spread_radius: Val::Px(spread),
        blur_radius: Val::Px(blur),
    }
}

fn spawn_menu_button<M: Component>(
    parent: &mut ChildBuilder,
    marker: M,
    label: &str,
    accent: Color,
    primary: bool,
    full_width: bool,
) {
    let style = if primary {
        MenuButtonStyle {
            normal_bg: theme::darken(accent, 0.22, 0.90),
            hover_bg: theme::darken(accent, 0.36, 0.98),
            pressed_bg: theme::darken(accent, 0.48, 1.0),
            normal_border: accent,
            hover_border: Color::WHITE,
            normal_shadow: theme::with_alpha(accent, 0.34),
            hover_shadow: theme::with_alpha(accent, 0.62),
        }
    } else {
        MenuButtonStyle {
            normal_bg: theme::SURFACE_ELEVATED,
            hover_bg: theme::darken(accent, 0.24, 0.95),
            pressed_bg: theme::darken(accent, 0.34, 0.98),
            normal_border: theme::with_alpha(accent, 0.55),
            hover_border: accent,
            normal_shadow: Color::srgba(0.0, 0.0, 0.0, 0.35),
            hover_shadow: theme::with_alpha(accent, 0.36),
        }
    };

    let mut cmd = parent.spawn((
        marker,
        style,
        Button,
        Node {
            width: if full_width { Val::Percent(100.0) } else { Val::Auto },
            min_width: if full_width {
                Val::Auto
            } else if primary {
                Val::Px(260.0)
            } else {
                Val::Px(170.0)
            },
            padding: UiRect::axes(
                Val::Px(if primary { 28.0 } else { 20.0 }),
                Val::Px(if primary { 14.0 } else { 11.0 }),
            ),
            border: UiRect::all(Val::Px(if primary { 2.0 } else { 1.5 })),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            ..default()
        },
        BorderRadius::all(Val::Px(6.0)),
        BorderColor(style.normal_border),
        BackgroundColor(style.normal_bg),
        card_shadow(
            style.normal_shadow,
            if primary { 18.0 } else { 10.0 },
            if primary { 1.5 } else { 0.0 },
            if primary { 0.0 } else { 4.0 },
        ),
    ));

    if primary {
        cmd.insert(PulseGlow {
            color: accent,
            min_blur: 14.0,
            max_blur: 26.0,
            min_alpha: 0.28,
            max_alpha: 0.58,
            speed: 3.2,
        });
    }

    cmd.with_children(|btn| {
        if primary {
            btn.spawn((
                Text::new(">>"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(accent),
            ));
        }
        btn.spawn((
            Text::new(label),
            TextFont {
                font_size: if primary { 19.0 } else { 15.0 },
                ..default()
            },
            TextColor(if primary { Color::WHITE } else { theme::TEXT_PRIMARY }),
        ));
    });
}

fn spawn_level_pips(
    parent: &mut ChildBuilder,
    current: u32,
    max: u32,
    highlight_next: bool,
    filled_col: Color,
    next_col: Color,
    empty_col: Color,
    pip_w: f32,
    pip_h: f32,
    gap: f32,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(gap),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|pips| {
            for seg in 0..max {
                let col = if seg < current {
                    filled_col
                } else if highlight_next && seg == current {
                    next_col
                } else {
                    empty_col
                };
                pips.spawn((
                    Node {
                        width: Val::Px(pip_w),
                        height: Val::Px(pip_h),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(1.5)),
                    BackgroundColor(col),
                ));
            }
        });
}

/// Renders 9-level weapon progress pips with taller, color-coded LV.5 (Violet) and LV.9 (Gold) evolution markers.
fn spawn_weapon_level_pips(
    parent: &mut ChildBuilder,
    current: u32,
    highlight_next: bool,
    pip_w: f32,
    pip_h: f32,
    milestone_extra_h: f32,
    gap: f32,
) {
    let cur_tier = WeaponKind::tier_for_level(current);
    let filled_col = WeaponKind::tier_color(cur_tier);
    let violet = WeaponKind::tier_color(1);
    let gold = WeaponKind::tier_color(2);

    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(gap),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|pips| {
            for seg in 0..WeaponKind::MAX_LEVEL {
                let lvl_num = seg + 1;
                let is_overdrive_pip = lvl_num == WeaponKind::OVERDRIVE_LEVEL;
                let is_apex_pip = lvl_num == WeaponKind::APEX_LEVEL;
                let h = if is_overdrive_pip || is_apex_pip {
                    pip_h + milestone_extra_h
                } else {
                    pip_h
                };

                let col = if seg < current {
                    if is_apex_pip {
                        gold
                    } else if is_overdrive_pip && cur_tier < 2 {
                        violet
                    } else {
                        filled_col
                    }
                } else if highlight_next && seg == current {
                    if is_apex_pip {
                        gold
                    } else if is_overdrive_pip {
                        violet
                    } else {
                        Color::WHITE
                    }
                } else if is_apex_pip {
                    theme::with_alpha(gold, 0.36)
                } else if is_overdrive_pip {
                    theme::with_alpha(violet, 0.36)
                } else {
                    theme::with_alpha(filled_col, 0.16)
                };

                pips.spawn((
                    Node {
                        width: Val::Px(pip_w),
                        height: Val::Px(h),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(1.5)),
                    BackgroundColor(col),
                ));
            }
        });
}

/// Renders visual weapon & passive icon tiles with level pips.
/// Reused in the live HUD Arsenal Dock, Level-Up modal, Pause menu, and Game Over debrief.
fn spawn_loadout_tiles(
    parent: &mut ChildBuilder,
    weapons: &[(WeaponKind, u32)],
    passives: &[(PassiveKind, u32)],
    icons: &UpgradeIcons,
    right_aligned: bool,
    compact: bool,
) {
    let align = if right_aligned {
        AlignItems::FlexEnd
    } else {
        AlignItems::Center
    };
    let justify = if right_aligned {
        JustifyContent::FlexEnd
    } else {
        JustifyContent::Center
    };

    let tile_w = if compact { 48.0 } else { 54.0 };
    let icon_sz = if compact { 32.0 } else { 36.0 };
    let pip_w = if compact { 5.5 } else { 6.5 };
    let weapon_pip_w = if compact { 3.0 } else { 3.6 };
    let weapon_pip_gap = if compact { 1.2 } else { 1.5 };

    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: align,
            row_gap: Val::Px(if compact { 6.0 } else { 8.0 }),
            ..default()
        })
        .with_children(|col| {
            // Weapons Row
            if !weapons.is_empty() {
                col.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: justify,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    for &(wk, lvl) in weapons.iter() {
                        let tier = WeaponKind::tier_for_level(lvl);
                        let tier_col = WeaponKind::tier_color(tier);
                        let border_col = if tier >= 1 {
                            tier_col
                        } else {
                            theme::with_alpha(theme::CYAN, 0.72)
                        };

                        row.spawn((
                            Node {
                                width: Val::Px(tile_w),
                                padding: UiRect::all(Val::Px(4.0)),
                                border: UiRect::all(Val::Px(if tier == 2 { 2.0 } else { 1.5 })),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(4.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(5.0)),
                            BorderColor(border_col),
                            BackgroundColor(theme::SURFACE_PANEL),
                            card_shadow(
                                theme::with_alpha(border_col, if tier >= 1 { 0.36 } else { 0.18 }),
                                if tier >= 1 { 12.0 } else { 8.0 },
                                0.0,
                                2.0,
                            ),
                        ))
                        .with_children(|tile| {
                            tile.spawn((
                                Node {
                                    width: Val::Px(icon_sz),
                                    height: Val::Px(icon_sz),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(3.0)),
                                ImageNode::new(icons.for_weapon(wk)),
                            ));

                            spawn_weapon_level_pips(
                                tile,
                                lvl,
                                false,
                                weapon_pip_w,
                                3.2,
                                1.6,
                                weapon_pip_gap,
                            );
                        });
                    }
                });
            }

            // Passives Row
            if !passives.is_empty() {
                col.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: justify,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    for &(pk, lvl) in passives.iter() {
                        let accent = pk.color();
                        let is_max = lvl >= PassiveKind::MAX_LEVEL;
                        let border_col = if is_max {
                            Color::WHITE
                        } else {
                            theme::with_alpha(accent, 0.75)
                        };

                        row.spawn((
                            Node {
                                width: Val::Px(tile_w - 4.0),
                                padding: UiRect::all(Val::Px(4.0)),
                                border: UiRect::all(Val::Px(1.2)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(3.5),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(9.0)),
                            BorderColor(border_col),
                            BackgroundColor(theme::SURFACE_PANEL),
                        ))
                        .with_children(|tile| {
                            tile.spawn((
                                Node {
                                    width: Val::Px(icon_sz - 4.0),
                                    height: Val::Px(icon_sz - 4.0),
                                    ..default()
                                },
                                ImageNode::new(icons.for_passive(pk)),
                            ));

                            spawn_level_pips(
                                tile,
                                lvl,
                                PassiveKind::MAX_LEVEL,
                                false,
                                accent,
                                Color::WHITE,
                                theme::with_alpha(accent, 0.16),
                                pip_w - 0.5,
                                3.0,
                                2.0,
                            );
                        });
                    }
                });
            }
        });
}

fn spawn_stat_tile(
    parent: &mut ChildBuilder,
    label: &str,
    value: String,
    sub: Option<String>,
    accent: Color,
) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(10.0)),
                border: UiRect {
                    top: Val::Px(2.0),
                    left: Val::Px(1.0),
                    right: Val::Px(1.0),
                    bottom: Val::Px(1.0),
                },
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            BorderRadius::all(Val::Px(6.0)),
            BorderColor(theme::with_alpha(accent, 0.50)),
            BackgroundColor(theme::SURFACE_DEEP),
        ))
        .with_children(|tile| {
            tile.spawn((
                Text::new(label),
                TextFont {
                    font_size: 10.5,
                    ..default()
                },
                TextColor(theme::TEXT_MUTED),
            ));
            tile.spawn((
                Text::new(value),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(accent),
            ));
            if let Some(sub_txt) = sub {
                tile.spawn((
                    Text::new(sub_txt),
                    TextFont {
                        font_size: 11.0,
                        ..default()
                    },
                    TextColor(theme::TEXT_SECONDARY),
                ));
            }
        });
}

fn apply_button_interaction(
    interaction: Interaction,
    style: &MenuButtonStyle,
    bg: &mut BackgroundColor,
    border: &mut BorderColor,
    shadow: Option<&mut BoxShadow>,
) {
    match interaction {
        Interaction::Pressed => {
            *bg = BackgroundColor(style.pressed_bg);
            *border = BorderColor(Color::WHITE);
            if let Some(s) = shadow {
                s.color = style.hover_shadow;
            }
        }
        Interaction::Hovered => {
            *bg = BackgroundColor(style.hover_bg);
            *border = BorderColor(style.hover_border);
            if let Some(s) = shadow {
                s.color = style.hover_shadow;
            }
        }
        Interaction::None => {
            *bg = BackgroundColor(style.normal_bg);
            *border = BorderColor(style.normal_border);
            if let Some(s) = shadow {
                s.color = style.normal_shadow;
            }
        }
    }
}

fn format_thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (idx, ch) in s.chars().enumerate() {
        if idx > 0 && (s.len() - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Scales the 1920x1080 Main Menu canvas uniformly and keeps the player skin selector bar
/// centered directly underneath the hovering 3D player model across every aspect ratio.
pub fn sync_title_ui_scale(
    windows: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    hero_q: Query<&TitleHeroShip>,
    mut carousel_q: Query<&mut Node, With<TitleShipCarouselBar>>,
    mut ui_scale: ResMut<UiScale>,
) {
    let Ok(win) = windows.get_single() else {
        return;
    };
    let scale_h = win.height() / 1080.0;
    let scale_w = win.width() / 1560.0;
    let scale = scale_h.min(scale_w).clamp(0.4, 2.0);
    ui_scale.0 = scale;

    if let (Ok((cam, cam_gt)), Ok(hero), Ok(mut bar_node)) = (
        cam_q.get_single(),
        hero_q.get_single(),
        carousel_q.get_single_mut(),
    ) {
        if let Ok(vp) = cam.world_to_viewport(cam_gt, hero.base_pos) {
            let ship_x = vp.x / scale;
            let col_w = 420.0;
            let max_left = (win.width() / scale - col_w - 20.0).max(20.0);
            bar_node.left = Val::Px((ship_x - col_w * 0.5).clamp(20.0, max_left));
        }
    }
}

// ===========================================================================
// PLAYING HUD
// ===========================================================================
pub fn ensure_hud_spawned(
    mut commands: Commands,
    icons: Res<UpgradeIcons>,
    existing: Query<Entity, With<HudRoot>>,
) {
    if !existing.is_empty() {
        return;
    }

    commands
        .spawn((
            HudRoot,
            GlobalZIndex(10),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
        ))
        .with_children(|root| {
            // ===============================================================
            // TOP HUD ZONE
            // ===============================================================
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|top| {
                // Edge-to-edge Neon XP Ribbon
                top.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(8.0),
                        border: UiRect::bottom(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor(theme::with_alpha(theme::CYAN, 0.35)),
                    BackgroundColor(theme::SURFACE_DEEP),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        HudWidget::XpBarFill,
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(theme::CYAN),
                        card_shadow(theme::with_alpha(theme::CYAN, 0.65), 10.0, 0.0, 1.0),
                    ));
                });

                // 3-Column Balanced Top Telemetry Row (Center clock stays locked dead-center!)
                top.spawn(Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .with_children(|row| {
                    // --- TOP LEFT: Level Badge + Wave + XP Combo ---
                    row.spawn(Node {
                        flex_basis: Val::Percent(36.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|left| {
                        // Level & XP Pill
                        left.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                border: UiRect {
                                    left: Val::Px(3.0),
                                    top: Val::Px(1.0),
                                    right: Val::Px(1.0),
                                    bottom: Val::Px(1.0),
                                },
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(9.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                            BorderColor(theme::with_alpha(theme::CYAN, 0.58)),
                            BackgroundColor(theme::SURFACE_PANEL),
                            card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.4), 10.0, 0.0, 3.0),
                        ))
                        .with_children(|lv_pill| {
                            lv_pill.spawn((
                                Node {
                                    width: Val::Px(22.0),
                                    height: Val::Px(22.0),
                                    ..default()
                                },
                                ImageNode::new(icons.hud_xp.clone()),
                            ));
                            lv_pill
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(1.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    col.spawn((
                                        HudText::Level,
                                        Text::new("LV 01"),
                                        TextFont {
                                            font_size: 17.0,
                                            ..default()
                                        },
                                        TextColor(theme::CYAN_BRIGHT),
                                    ));
                                    col.spawn((
                                        HudText::XpPct,
                                        Text::new("XP 0%"),
                                        TextFont {
                                            font_size: 10.5,
                                            ..default()
                                        },
                                        TextColor(theme::TEXT_MUTED),
                                    ));
                                });
                        });

                        // Wave Chip
                        left.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(11.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                            BorderColor(theme::BORDER_SUBTLE),
                            BackgroundColor(theme::SURFACE_PANEL),
                        ))
                        .with_children(|wave_pill| {
                            wave_pill.spawn((
                                Node {
                                    width: Val::Px(18.0),
                                    height: Val::Px(18.0),
                                    ..default()
                                },
                                ImageNode::new(icons.hud_wave.clone()),
                            ));
                            wave_pill.spawn((
                                HudText::Wave,
                                Text::new("WAVE 01"),
                                TextFont {
                                    font_size: 13.5,
                                    ..default()
                                },
                                TextColor(theme::TEXT_SECONDARY),
                            ));
                        });

                        // Dynamic XP Combo Chip (appears when chaining gems)
                        left.spawn((
                            HudWidget::XpComboChip,
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                display: Display::None,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                            BorderColor(theme::AMBER),
                            BackgroundColor(theme::darken(theme::AMBER, 0.20, 0.90)),
                            card_shadow(theme::with_alpha(theme::AMBER, 0.35), 10.0, 0.0, 0.0),
                        ))
                        .with_children(|combo| {
                            combo.spawn((
                                HudText::XpCombo,
                                Text::new("x2 COMBO"),
                                TextFont {
                                    font_size: 12.5,
                                    ..default()
                                },
                                TextColor(theme::AMBER),
                            ));
                        });
                    });

                    // --- TOP CENTER: Chronometer Capsule ---
                    row.spawn(Node {
                        flex_basis: Val::Percent(28.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|center| {
                        center
                            .spawn((
                                Node {
                                    min_width: Val::Px(168.0),
                                    padding: UiRect::axes(Val::Px(22.0), Val::Px(6.0)),
                                    border: UiRect {
                                        top: Val::Px(2.0),
                                        bottom: Val::Px(1.0),
                                        left: Val::Px(1.0),
                                        right: Val::Px(1.0),
                                    },
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(1.0),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(8.0)),
                                BorderColor(theme::BORDER_MEDIUM),
                                BackgroundColor(theme::SURFACE_PANEL),
                                card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.45), 12.0, 0.0, 4.0),
                            ))
                            .with_children(|clock| {
                                clock.spawn((
                                    HudText::Timer,
                                    Text::new("00:00"),
                                    TextFont {
                                        font_size: 28.0,
                                        ..default()
                                    },
                                    TextColor(theme::TEXT_PRIMARY),
                                ));
                                clock.spawn((
                                    HudText::NextBoss,
                                    Text::new("BOSS IN 03:00"),
                                    TextFont {
                                        font_size: 10.5,
                                        ..default()
                                    },
                                    TextColor(theme::TEXT_MUTED),
                                ));
                            });
                    });

                    // --- TOP RIGHT: Kills Counter + Bosses Defeated ---
                    row.spawn(Node {
                        flex_basis: Val::Percent(36.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::FlexEnd,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|right| {
                        // Bosses Defeated Chip (shown once >= 1 boss defeated)
                        right
                            .spawn((
                                HudWidget::BossCountChip,
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
                                    border: UiRect::all(Val::Px(1.2)),
                                    display: Display::None,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(6.0)),
                                BorderColor(theme::with_alpha(theme::AMBER, 0.65)),
                                BackgroundColor(theme::SURFACE_PANEL),
                            ))
                            .with_children(|bc| {
                                bc.spawn((
                                    Node {
                                        width: Val::Px(16.0),
                                        height: Val::Px(16.0),
                                        ..default()
                                    },
                                    ImageNode::new(icons.hud_boss.clone()),
                                ));
                                bc.spawn((
                                    HudText::BossCount,
                                    Text::new("x0"),
                                    TextFont {
                                        font_size: 14.0,
                                        ..default()
                                    },
                                    TextColor(theme::AMBER),
                                ));
                            });

                        // Hostiles Purged Pill
                        right
                            .spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                                    border: UiRect {
                                        right: Val::Px(3.0),
                                        top: Val::Px(1.0),
                                        left: Val::Px(1.0),
                                        bottom: Val::Px(1.0),
                                    },
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(6.0)),
                                BorderColor(theme::with_alpha(theme::MAGENTA, 0.58)),
                                BackgroundColor(theme::SURFACE_PANEL),
                                card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.4), 10.0, 0.0, 3.0),
                            ))
                            .with_children(|kills| {
                                kills
                                    .spawn(Node {
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::FlexEnd,
                                        row_gap: Val::Px(1.0),
                                        ..default()
                                    })
                                    .with_children(|col| {
                                        col.spawn((
                                            Text::new("PURGED"),
                                            TextFont {
                                                font_size: 10.0,
                                                ..default()
                                            },
                                            TextColor(theme::TEXT_MUTED),
                                        ));
                                        col.spawn((
                                            HudText::Kills,
                                            Text::new("0"),
                                            TextFont {
                                                font_size: 19.0,
                                                ..default()
                                            },
                                            TextColor(theme::MAGENTA),
                                        ));
                                    });
                                kills.spawn((
                                    Node {
                                        width: Val::Px(22.0),
                                        height: Val::Px(22.0),
                                        ..default()
                                    },
                                    ImageNode::new(icons.hud_kills.clone()),
                                ));
                            });
                    });
                });

                // --- BOSS DREADNOUGHT HEALTH BAR (hidden unless boss alive) ---
                top.spawn((
                    HudWidget::BossBarContainer,
                    Node {
                        width: Val::Px(500.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                        margin: UiRect::top(Val::Px(2.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        display: Display::None,
                        ..default()
                    },
                    BorderRadius::all(Val::Px(8.0)),
                    BorderColor(theme::CRIMSON),
                    BackgroundColor(Color::srgba(0.11, 0.03, 0.06, 0.92)),
                    card_shadow(theme::with_alpha(theme::CRIMSON, 0.42), 18.0, 1.0, 2.0),
                ))
                .with_children(|boss| {
                    boss.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                Node {
                                    width: Val::Px(18.0),
                                    height: Val::Px(18.0),
                                    ..default()
                                },
                                ImageNode::new(icons.hud_boss.clone()),
                            ));
                            left.spawn((
                                HudText::BossName,
                                Text::new("DREADNOUGHT MK-1"),
                                TextFont {
                                    font_size: 13.5,
                                    ..default()
                                },
                                TextColor(theme::CRIMSON_BRIGHT),
                            ));
                        });

                        hdr.spawn((
                            HudText::BossPct,
                            Text::new("100%"),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(theme::AMBER),
                        ));
                    });

                    boss.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(12.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(3.0)),
                        BorderColor(theme::with_alpha(theme::CRIMSON, 0.65)),
                        BackgroundColor(theme::SURFACE_DEEP),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            HudWidget::BossBarFill,
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(2.0)),
                            BackgroundColor(theme::CRIMSON),
                        ));
                    });
                });

                // --- DYNAMIC WAVE / EVENT NOTIFICATION RIBBON ---
                top.spawn((
                    HudWidget::BannerContainer,
                    Node {
                        margin: UiRect::top(Val::Px(10.0)),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        display: Display::None,
                        ..default()
                    },
                    BorderRadius::all(Val::Px(6.0)),
                    BorderColor(theme::CYAN),
                    BackgroundColor(theme::SURFACE_PANEL_SOLID),
                    card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.52), 16.0, 0.0, 4.0),
                ))
                .with_children(|banner| {
                    banner.spawn((
                        HudWidget::BannerAccentRail,
                        Node {
                            width: Val::Px(4.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(2.0)),
                        BackgroundColor(theme::CYAN),
                    ));
                    banner.spawn((
                        HudText::Banner,
                        Text::new(""),
                        TextFont {
                            font_size: 16.5,
                            ..default()
                        },
                        TextColor(theme::CYAN),
                    ));
                    banner.spawn((
                        HudWidget::BannerAccentRail,
                        Node {
                            width: Val::Px(4.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(2.0)),
                        BackgroundColor(theme::CYAN),
                    ));
                });
            });

            // ===============================================================
            // BOTTOM HUD ZONE: VITALS DECK (LEFT) & VISUAL ARSENAL DOCK (RIGHT)
            // ===============================================================
            root.spawn(Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(16.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|bot| {
                // --- BOTTOM-LEFT: VITALS & MOBILITY DECK ---
                bot.spawn((
                    HudWidget::VitalsCard,
                    Node {
                        width: Val::Px(296.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                        border: UiRect {
                            left: Val::Px(3.0),
                            top: Val::Px(1.0),
                            right: Val::Px(1.0),
                            bottom: Val::Px(1.0),
                        },
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(8.0)),
                    BorderColor(theme::with_alpha(theme::CYAN, 0.50)),
                    BackgroundColor(theme::SURFACE_PANEL),
                    card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.45), 14.0, 0.0, 4.0),
                ))
                .with_children(|vitals| {
                    // HP Section
                    vitals
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|hp_sec| {
                            hp_sec
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    hdr.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|lbl| {
                                        lbl.spawn((
                                            Node {
                                                width: Val::Px(16.0),
                                                height: Val::Px(16.0),
                                                ..default()
                                            },
                                            ImageNode::new(icons.hud_hp.clone()),
                                        ));
                                        lbl.spawn((
                                            Text::new("HULL INTEGRITY"),
                                            TextFont {
                                                font_size: 11.0,
                                                ..default()
                                            },
                                            TextColor(theme::TEXT_SECONDARY),
                                        ));
                                    });

                                    hdr.spawn((
                                        HudText::HpValue,
                                        Text::new("100 / 100"),
                                        TextFont {
                                            font_size: 13.5,
                                            ..default()
                                        },
                                        TextColor(theme::TEXT_PRIMARY),
                                    ));
                                });

                            hp_sec
                                .spawn((
                                    HudWidget::HpBarTrack,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(13.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(4.0)),
                                    BorderColor(theme::with_alpha(theme::EMERALD, 0.55)),
                                    BackgroundColor(theme::SURFACE_DEEP),
                                ))
                                .with_children(|track| {
                                    track.spawn((
                                        HudWidget::HpBarFill,
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Percent(100.0),
                                            ..default()
                                        },
                                        BorderRadius::all(Val::Px(3.0)),
                                        BackgroundColor(theme::EMERALD),
                                    ));
                                });
                        });

                    // Dash Section
                    vitals
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.5),
                            ..default()
                        })
                        .with_children(|dash_sec| {
                            dash_sec
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    hdr.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(6.0),
                                        ..default()
                                    })
                                    .with_children(|lbl| {
                                        lbl.spawn((
                                            Node {
                                                width: Val::Px(15.0),
                                                height: Val::Px(15.0),
                                                ..default()
                                            },
                                            ImageNode::new(icons.hud_dash.clone()),
                                        ));
                                        lbl.spawn((
                                            Text::new("NEON DASH"),
                                            TextFont {
                                                font_size: 10.5,
                                                ..default()
                                            },
                                            TextColor(theme::TEXT_MUTED),
                                        ));
                                    });

                                    hdr.spawn((
                                        HudText::DashStatus,
                                        Text::new("READY"),
                                        TextFont {
                                            font_size: 11.5,
                                            ..default()
                                        },
                                        TextColor(theme::CYAN_BRIGHT),
                                    ));
                                });

                            dash_sec
                                .spawn((
                                    HudWidget::DashBarTrack,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Px(8.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(3.0)),
                                    BorderColor(theme::with_alpha(theme::CYAN, 0.50)),
                                    BackgroundColor(theme::SURFACE_DEEP),
                                ))
                                .with_children(|track| {
                                    track.spawn((
                                        HudWidget::DashBarFill,
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Percent(100.0),
                                            ..default()
                                        },
                                        BorderRadius::all(Val::Px(2.0)),
                                        BackgroundColor(theme::CYAN),
                                    ));
                                });
                        });
                });

                // --- BOTTOM-RIGHT: VISUAL ARSENAL & MODULES DOCK ---
                bot.spawn((
                    LoadoutDock::default(),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ));
            });
        });
}

pub fn update_hud_system(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<RunData>,
    icons: Res<UpgradeIcons>,
    player_q: Query<&Player>,
    enemies_q: Query<&Enemy>,
    mut widgets: Query<(
        &HudWidget,
        &mut Node,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&mut BoxShadow>,
    )>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut dock_q: Query<(Entity, &mut LoadoutDock)>,
) {
    let t = time.elapsed_secs();
    let mins = (run.elapsed as u32) / 60;
    let secs = (run.elapsed as u32) % 60;
    let xp_pct = (run.xp / run.xp_to_next.max(1.0) * 100.0).clamp(0.0, 100.0);

    // Prioritize the highest-tier live boss if more than one is active
    let boss = enemies_q
        .iter()
        .filter(|e| e.kind.is_boss() && e.hp > 0.0)
        .max_by_key(|e| (e.boss_cycle, e.kind.boss_tier()));
    let boss_pct = boss
        .map(|b| (b.hp / b.max_hp.max(1.0) * 100.0).clamp(0.0, 100.0))
        .unwrap_or(0.0);
    let boss_accent = boss
        .map(|b| b.kind.boss_color())
        .unwrap_or(theme::CRIMSON);
    let (next_boss_kind, _) = EnemyKind::boss_for_spawn_index(run.bosses_spawned);

    let time_to_boss = (run.next_boss_time - run.elapsed).max(0.0);

    let player_opt = player_q.get_single().ok();
    let (hp, max_hp, hp_pct, dash_ready, dash_pct, dash_cd) = if let Some(p) = player_opt {
        let hp_p = (p.hp / p.max_hp.max(1.0) * 100.0).clamp(0.0, 100.0);
        let d_ready = p.dash_cooldown <= 0.0;
        let d_p = if d_ready {
            100.0
        } else {
            ((1.0 - p.dash_cooldown / p.dash_max_cooldown.max(0.01)) * 100.0).clamp(0.0, 100.0)
        };
        (p.hp, p.max_hp, hp_p, d_ready, d_p, p.dash_cooldown)
    } else {
        (0.0, 100.0, 0.0, false, 0.0, 0.0)
    };

    // Dynamic HP color state (Emerald -> Amber -> Pulsing Critical Crimson)
    let hp_critical = hp_pct > 0.0 && hp_pct <= 28.0;
    let hp_color = if hp_pct > 55.0 {
        theme::EMERALD
    } else if hp_pct > 28.0 {
        theme::AMBER
    } else {
        theme::CRIMSON
    };
    let crit_pulse = 0.5 + 0.5 * (t * 8.0).sin();

    // Update all HUD widgets in a single conflict-free pass
    for (kind, mut node, bg, border, shadow) in widgets.iter_mut() {
        match *kind {
            HudWidget::XpBarFill => {
                node.width = Val::Percent(xp_pct);
            }
            HudWidget::HpBarFill => {
                node.width = Val::Percent(hp_pct);
                if let Some(mut bg) = bg {
                    *bg = BackgroundColor(hp_color);
                }
            }
            HudWidget::HpBarTrack => {
                if let Some(mut border) = border {
                    *border = BorderColor(theme::with_alpha(hp_color, 0.60));
                }
            }
            HudWidget::VitalsCard => {
                if let Some(mut border) = border {
                    *border = if hp_critical {
                        BorderColor(theme::with_alpha(theme::CRIMSON, 0.55 + 0.45 * crit_pulse))
                    } else {
                        BorderColor(theme::with_alpha(theme::CYAN, 0.50))
                    };
                }
                if let Some(mut shadow) = shadow {
                    if hp_critical {
                        shadow.color = theme::with_alpha(theme::CRIMSON, 0.20 + 0.35 * crit_pulse);
                        shadow.blur_radius = Val::Px(14.0 + 10.0 * crit_pulse);
                    } else {
                        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.45);
                        shadow.blur_radius = Val::Px(14.0);
                    }
                }
            }
            HudWidget::DashBarFill => {
                node.width = Val::Percent(dash_pct);
                if let Some(mut bg) = bg {
                    *bg = BackgroundColor(if dash_ready {
                        theme::CYAN
                    } else {
                        theme::with_alpha(theme::CYAN, 0.45)
                    });
                }
            }
            HudWidget::DashBarTrack => {
                if let Some(mut border) = border {
                    *border = BorderColor(if dash_ready {
                        theme::with_alpha(theme::CYAN, 0.72)
                    } else {
                        theme::BORDER_SUBTLE
                    });
                }
            }
            HudWidget::BossBarContainer => {
                if boss.is_some() {
                    node.display = Display::Flex;
                    let bp = 0.5 + 0.5 * (t * 5.0).sin();
                    if let Some(mut border) = border {
                        *border = BorderColor(theme::with_alpha(boss_accent, 0.65 + 0.35 * bp));
                    }
                    if let Some(mut shadow) = shadow {
                        shadow.color = theme::with_alpha(boss_accent, 0.25 + 0.30 * bp);
                    }
                } else {
                    node.display = Display::None;
                }
            }
            HudWidget::BossBarFill => {
                node.width = Val::Percent(boss_pct);
                if let Some(mut bg) = bg {
                    *bg = BackgroundColor(boss_accent);
                }
            }
            HudWidget::BannerContainer => {
                if let Some((_, col, _)) = run.banner {
                    node.display = Display::Flex;
                    if let Some(mut border) = border {
                        *border = BorderColor(theme::with_alpha(col, 0.78));
                    }
                } else {
                    node.display = Display::None;
                }
            }
            HudWidget::BannerAccentRail => {
                if let Some((_, col, _)) = run.banner {
                    if let Some(mut bg) = bg {
                        *bg = BackgroundColor(col);
                    }
                }
            }
            HudWidget::XpComboChip => {
                node.display = if run.xp_combo >= 2 {
                    Display::Flex
                } else {
                    Display::None
                };
            }
            HudWidget::BossCountChip => {
                node.display = if run.bosses_defeated > 0 {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        }
    }

    // Update all HUD text readouts in a single pass
    for (role, mut text, mut color) in texts.iter_mut() {
        match *role {
            HudText::Timer => {
                **text = format!("{:02}:{:02}", mins, secs);
            }
            HudText::NextBoss => {
                if let Some(b) = boss {
                    **text = format!("{} ACTIVE", b.kind.boss_short_name());
                    *color = TextColor(boss_accent);
                } else {
                    let bm = (time_to_boss as u32) / 60;
                    let bs = (time_to_boss as u32) % 60;
                    **text = format!("{} IN {:02}:{:02}", next_boss_kind.boss_short_name(), bm, bs);
                    *color = if time_to_boss <= 10.0 {
                        TextColor(next_boss_kind.boss_color())
                    } else {
                        TextColor(theme::TEXT_MUTED)
                    };
                }
            }
            HudText::Level => {
                **text = format!("LV {:02}", run.level);
            }
            HudText::XpPct => {
                **text = format!("XP {:02.0}%", xp_pct);
            }
            HudText::Wave => {
                **text = format!("WAVE {:02}", run.wave_index.max(1));
            }
            HudText::XpCombo => {
                **text = format!("x{} COMBO", run.xp_combo);
            }
            HudText::Kills => {
                **text = format!("{}", run.kills);
            }
            HudText::BossCount => {
                **text = format!("x{}", run.bosses_defeated);
            }
            HudText::BossName => {
                if let Some(b) = boss {
                    **text = if b.boss_cycle > 1 {
                        format!("{} MK-{}", b.kind.boss_title(), b.boss_cycle)
                    } else {
                        b.kind.boss_title().to_string()
                    };
                    *color = TextColor(boss_accent);
                }
            }
            HudText::BossPct => {
                **text = format!("{:.0}%", boss_pct.ceil());
            }
            HudText::Banner => {
                if let Some((ref msg, col, _)) = run.banner {
                    **text = msg.clone();
                    *color = TextColor(col);
                }
            }
            HudText::HpValue => {
                **text = format!("{:.0} / {:.0}", hp.ceil(), max_hp);
                *color = TextColor(if hp_critical {
                    theme::CRIMSON_BRIGHT
                } else {
                    theme::TEXT_PRIMARY
                });
            }
            HudText::DashStatus => {
                if dash_ready {
                    **text = "READY".to_string();
                    *color = TextColor(theme::CYAN_BRIGHT);
                } else {
                    **text = format!("RECHARGING {:.1}s", dash_cd);
                    *color = TextColor(theme::TEXT_MUTED);
                }
            }
        }
    }

    // Refresh Visual Arsenal & Modules Dock only when player loadout changes
    if let (Some(player), Ok((dock_ent, mut dock_state))) = (player_opt, dock_q.get_single_mut()) {
        let cur_weapons: Vec<(WeaponKind, u32)> =
            player.weapons.iter().map(|w| (w.kind, w.level)).collect();
        let cur_passives: Vec<(PassiveKind, u32)> =
            player.passives.iter().map(|p| (p.kind, p.level)).collect();

        if dock_state.weapons != cur_weapons || dock_state.passives != cur_passives {
            dock_state.weapons = cur_weapons.clone();
            dock_state.passives = cur_passives.clone();

            commands
                .entity(dock_ent)
                .despawn_descendants()
                .with_children(|dock| {
                    spawn_loadout_tiles(dock, &cur_weapons, &cur_passives, &icons, true, true);
                });
        }
    }
}

