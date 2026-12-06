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
// MAIN MENU (SPEC.md 1920x1080 SYNTHWAVE DESIGN + RIGHT-SIDE MODEL CAROUSEL)
// ===========================================================================
pub fn spawn_title_screen(
    mut commands: Commands,
    run: Res<RunData>,
    icons: Res<UpgradeIcons>,
    fonts: Res<GameFonts>,
    selected_ship: Res<SelectedShip>,
    mut menu_state: ResMut<TitleMenuState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ui_scale: ResMut<UiScale>,
) {
    menu_state.focus = TitleMenuFocus::StartRun;
    menu_state.carousel_slide_offset = 0.0;
    menu_state.carousel_yaw_kick = 0.0;
    menu_state.scroll_cooldown = 0.0;

    if let Ok(win) = windows.get_single() {
        let scale_h = win.height() / 1080.0;
        let scale_w = win.width() / 1560.0;
        ui_scale.0 = scale_h.min(scale_w).clamp(0.4, 2.0);
    }

    let has_record = run.best_time > 0.0 || run.best_kills > 0;
    let survived_str = if has_record {
        let mins = (run.best_time as u32) / 60;
        let secs = (run.best_time as u32) % 60;
        format!("{:02}:{:02}", mins, secs)
    } else {
        "—".to_string()
    };
    let kills_str = if has_record {
        format_thousands(run.best_kills)
    } else {
        "—".to_string()
    };
    let level_str = if has_record {
        format!("{}", run.best_level.max(1))
    } else {
        "—".to_string()
    };
    let bosses_str = if has_record {
        format!("{}", run.best_bosses)
    } else {
        "—".to_string()
    };

    commands
        .spawn((
            TitleScreenRoot,
            GlobalZIndex(100),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|root| {
            // ===============================================================
            // LEFT COLUMN (SPEC: left 140, top 140, width 940, gap 18)
            // ===============================================================
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(140.0),
                top: Val::Px(140.0),
                width: Val::Px(940.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                ..default()
            })
            .with_children(|left| {
                // 2-Line Title "NEON / SURVIVOR" with +6px magenta offset & subtle cyan rim
                left.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|title_wrap| {
                    for (line_idx, word) in ["NEON", "SURVIVOR"].iter().enumerate() {
                        title_wrap
                            .spawn(Node {
                                margin: if line_idx == 0 {
                                    UiRect::bottom(Val::Px(-14.0))
                                } else {
                                    UiRect::ZERO
                                },
                                ..default()
                            })
                            .with_children(|line| {
                                // Hard magenta offset copy (+6px right / +6px down)
                                line.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(6.0),
                                        top: Val::Px(6.0),
                                        ..default()
                                    },
                                    Text::new(*word),
                                    TextFont {
                                        font: fonts.display_black.clone(),
                                        font_size: 120.0,
                                        ..default()
                                    },
                                    TextColor(theme::MENU_MAGENTA_OFFSET),
                                ));
                                // Subtle cyan ambient glow rim behind foreground text
                                line.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(-2.0),
                                        top: Val::Px(-1.5),
                                        ..default()
                                    },
                                    Text::new(*word),
                                    TextFont {
                                        font: fonts.display_black.clone(),
                                        font_size: 120.0,
                                        ..default()
                                    },
                                    TextColor(theme::with_alpha(theme::MENU_ACCENT, 0.32)),
                                ));
                                // Foreground title text (#F6F4FF)
                                line.spawn((
                                    Text::new(*word),
                                    TextFont {
                                        font: fonts.display_black.clone(),
                                        font_size: 120.0,
                                        ..default()
                                    },
                                    TextColor(theme::MENU_TEXT_STRONG),
                                ));
                            });
                    }
                });

                // Navigation Stack (margin-top 40, width 520, gap 12)
                left.spawn(Node {
                    margin: UiRect::top(Val::Px(40.0)),
                    width: Val::Px(520.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|nav| {
                    // PRIMARY BUTTON: START RUN (height 68, padding 0 28, radius 4, bg #22F0FF)
                    nav.spawn((
                        TitleMenuButton {
                            action: TitleMenuFocus::StartRun,
                        },
                        Button,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(68.0),
                            padding: UiRect::horizontal(Val::Px(28.0)),
                            border: UiRect::all(Val::Px(0.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(4.0)),
                        BorderColor(Color::NONE),
                        BackgroundColor(theme::MENU_ACCENT),
                        card_shadow(theme::with_alpha(theme::MENU_ACCENT, 0.50), 36.0, 0.0, 0.0),
                    ))
                    .with_children(|btn| {
                        btn.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(16.0),
                            ..default()
                        })
                        .with_children(|lbl_row| {
                            lbl_row.spawn((
                                Node {
                                    width: Val::Px(18.0),
                                    height: Val::Px(20.0),
                                    ..default()
                                },
                                ImageNode::new(icons.ui_play_icon.clone()),
                            ));
                            lbl_row.spawn((
                                Text::new("START RUN"),
                                TextFont {
                                    font: fonts.display_bold.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(theme::MENU_INK),
                            ));
                        });
                    });

                    // SECONDARY BUTTON: QUIT (height 60, padding 0 28, radius 4)
                    nav.spawn((
                        TitleMenuButton {
                            action: TitleMenuFocus::Quit,
                        },
                        Button,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(60.0),
                            padding: UiRect::horizontal(Val::Px(28.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(4.0)),
                        BorderColor(theme::MENU_STROKE_SOFT),
                        BackgroundColor(theme::MENU_BTN_SECONDARY),
                        card_shadow(Color::NONE, 20.0, 0.0, 0.0),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            TitleQuitLabel,
                            Text::new("QUIT"),
                            TextFont {
                                font: fonts.display_medium.clone(),
                                font_size: 20.0,
                                ..default()
                            },
                            TextColor(theme::MENU_TEXT),
                        ));
                    });
                });
            });

            // ===============================================================
            // RIGHT COLUMN: CHASSIS CAROUSEL + BEST RUN STACKED UNDER 3D HERO SHIP
            // ===============================================================
            root.spawn((
                TitleShipCarouselBar,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(1220.0),
                    top: Val::Px(688.0),
                    width: Val::Px(420.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(14.0),
                    ..default()
                },
            ))
            .with_children(|right_col| {
                // Player Model Carousel Bar
                right_col
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(6.0)),
                        BorderColor(theme::with_alpha(theme::MENU_ACCENT, 0.35)),
                        BackgroundColor(theme::MENU_PANEL),
                        card_shadow(theme::with_alpha(theme::MENU_ACCENT, 0.12), 32.0, 0.0, 0.0),
                    ))
                    .with_children(|bar| {
                // Left scroll button (<)
                bar.spawn((
                    ShipScrollButton { dir: -1 },
                    Button,
                    Node {
                        width: Val::Px(38.0),
                        height: Val::Px(38.0),
                        min_width: Val::Px(38.0),
                        border: UiRect::all(Val::Px(1.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Val::Px(4.0)),
                    BorderColor(theme::with_alpha(theme::MENU_ACCENT, 0.35)),
                    BackgroundColor(theme::MENU_BTN_SECONDARY),
                    card_shadow(Color::NONE, 14.0, 0.0, 0.0),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node {
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                        ImageNode::new(icons.ui_chevron_left.clone()),
                    ));
                });

                // Center: Micro-label + Current Ship Name + 8 Scrollable Indicator Dots
                bar.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn((
                        Text::new("CHASSIS"),
                        TextFont {
                            font: fonts.body_semibold.clone(),
                            font_size: 10.5,
                            ..default()
                        },
                        TextColor(theme::MENU_TEXT_DIM),
                    ));

                    mid.spawn((
                        TitleShipNameText,
                        Text::new(selected_ship.kind.name()),
                        TextFont {
                            font: fonts.display_bold.clone(),
                            font_size: 13.5,
                            ..default()
                        },
                        TextColor(theme::MENU_TEXT_STRONG),
                    ));

                    mid.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|dots| {
                        for &kind in PlayerShipKind::ALL.iter() {
                            let is_sel = kind == selected_ship.kind;
                            dots.spawn((
                                TitleShipDot { kind },
                                Button,
                                Node {
                                    width: Val::Px(if is_sel { 22.0 } else { 7.0 }),
                                    height: Val::Px(5.0),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(3.0)),
                                BackgroundColor(if is_sel {
                                    theme::MENU_ACCENT
                                } else {
                                    theme::MENU_STROKE_SOFT
                                }),
                            ));
                        }
                    });
                });

                // Right scroll button (>)
                bar.spawn((
                    ShipScrollButton { dir: 1 },
                    Button,
                    Node {
                        width: Val::Px(38.0),
                        height: Val::Px(38.0),
                        min_width: Val::Px(38.0),
                        border: UiRect::all(Val::Px(1.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Val::Px(4.0)),
                    BorderColor(theme::with_alpha(theme::MENU_ACCENT, 0.35)),
                    BackgroundColor(theme::MENU_BTN_SECONDARY),
                    card_shadow(Color::NONE, 14.0, 0.0, 0.0),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node {
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                        ImageNode::new(icons.ui_chevron_right.clone()),
                    ));
                });
            });

                // Best Run Panel (stacked directly beneath the model chooser)
                right_col
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(28.0), Val::Px(24.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(16.0),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(6.0)),
                        BorderColor(theme::with_alpha(theme::MENU_ACCENT, 0.35)),
                        BackgroundColor(theme::MENU_PANEL),
                        card_shadow(theme::with_alpha(theme::MENU_ACCENT, 0.12), 40.0, 0.0, 0.0),
                    ))
                    .with_children(|panel| {
                // Header row
                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Baseline,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("BEST RUN"),
                            TextFont {
                                font: fonts.display_bold.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(theme::MENU_ACCENT),
                        ));
                        hdr.spawn((
                            Text::new("Personal record"),
                            TextFont {
                                font: fonts.body_regular.clone(),
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(theme::MENU_TEXT_DIM),
                        ));
                    });

                // Stat Row (SURVIVED | KILLS)
                let spawn_best_cell =
                    |row: &mut ChildBuilder, label: &str, value: String, val_col: Color| {
                        row.spawn(Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            ..default()
                        })
                        .with_children(|cell| {
                            cell.spawn((
                                Text::new(label),
                                TextFont {
                                    font: fonts.body_regular.clone(),
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(theme::MENU_TEXT_DIM),
                            ));
                            cell.spawn((
                                Text::new(value),
                                TextFont {
                                    font: fonts.display_bold.clone(),
                                    font_size: 30.0,
                                    ..default()
                                },
                                TextColor(val_col),
                            ));
                        });
                    };

                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(24.0),
                        ..default()
                    })
                    .with_children(|r1| {
                        spawn_best_cell(r1, "SURVIVED", survived_str, theme::MENU_TEXT_STRONG);
                        spawn_best_cell(r1, "KILLS", kills_str, theme::MENU_TEXT_STRONG);
                    });

                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(24.0),
                        ..default()
                    })
                    .with_children(|r2| {
                        spawn_best_cell(r2, "LEVEL", level_str, theme::MENU_TEXT_STRONG);
                        spawn_best_cell(r2, "DREADNOUGHTS", bosses_str, theme::MENU_BOSS);
                    });
                });
            });
        });
}

pub fn title_screen_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel_ev: EventReader<MouseWheel>,
    mut selected_ship: ResMut<SelectedShip>,
    mut menu_state: ResMut<TitleMenuState>,
    mut start_ev: EventWriter<StartNewRunEvent>,
    mut exit_ev: EventWriter<AppExit>,
    mut sfx: EventWriter<SfxEvent>,
    mut nav_btns: Query<
        (
            Ref<Interaction>,
            &TitleMenuButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut BoxShadow,
        ),
        (Without<ShipScrollButton>, Without<TitleShipDot>),
    >,
    mut quit_label_q: Query<&mut TextColor, (With<TitleQuitLabel>, Without<TitleShipNameText>)>,
    mut scroll_btns: Query<
        (
            Ref<Interaction>,
            &ShipScrollButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut BoxShadow,
        ),
        (Without<TitleMenuButton>, Without<TitleShipDot>),
    >,
    mut dots_q: Query<
        (
            Ref<Interaction>,
            &TitleShipDot,
            &mut Node,
            &mut BackgroundColor,
        ),
        (Without<TitleMenuButton>, Without<ShipScrollButton>),
    >,
    mut ship_name_q: Query<&mut Text, With<TitleShipNameText>>,
) {
    let dt = time.delta_secs();
    menu_state.scroll_cooldown = (menu_state.scroll_cooldown - dt).max(0.0);

    // Up / Down keyboard menu focus (Start Run <-> Quit)
    if keys.just_pressed(KeyCode::ArrowUp)
        || keys.just_pressed(KeyCode::KeyW)
        || keys.just_pressed(KeyCode::ArrowDown)
        || keys.just_pressed(KeyCode::KeyS)
    {
        menu_state.focus = match menu_state.focus {
            TitleMenuFocus::StartRun => TitleMenuFocus::Quit,
            TitleMenuFocus::Quit => TitleMenuFocus::StartRun,
        };
        sfx.send(SfxEvent::UiFocus);
    }

    // Enter / Space activates focused nav item
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        sfx.send(SfxEvent::UiConfirm);
        match menu_state.focus {
            TitleMenuFocus::StartRun => {
                start_ev.send(StartNewRunEvent);
            }
            TitleMenuFocus::Quit => {
                exit_ev.send(AppExit::Success);
            }
        }
        return;
    }

    // Scroll left / right through the 8 player models (keyboard A/D or Left/Right, mouse wheel, or clicks)
    let mut step_dir: i32 = 0;
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        step_dir = -1;
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        step_dir = 1;
    }

    // Mouse wheel / trackpad horizontal or vertical scroll cycles models cleanly
    let mut wheel_dx = 0.0_f32;
    let mut wheel_dy = 0.0_f32;
    for ev in wheel_ev.read() {
        wheel_dx += ev.x;
        wheel_dy += ev.y;
    }
    if step_dir == 0 && menu_state.scroll_cooldown <= 0.0 {
        let scroll_val = if wheel_dx.abs() > wheel_dy.abs() {
            wheel_dx
        } else {
            -wheel_dy
        };
        if scroll_val > 0.05 {
            step_dir = 1;
            menu_state.scroll_cooldown = 0.16;
        } else if scroll_val < -0.05 {
            step_dir = -1;
            menu_state.scroll_cooldown = 0.16;
        }
    }

    // Left / Right chevron button interactions
    for (interaction, btn, mut bg, mut border, mut shadow) in scroll_btns.iter_mut() {
        if interaction.is_changed() {
            match *interaction {
                Interaction::Pressed => {
                    step_dir = btn.dir;
                    *bg = BackgroundColor(theme::darken(theme::MENU_ACCENT, 0.35, 0.96));
                    *border = BorderColor(Color::WHITE);
                    shadow.color = theme::with_alpha(theme::MENU_ACCENT, 0.50);
                }
                Interaction::Hovered => {
                    *bg = BackgroundColor(theme::darken(theme::MENU_ACCENT, 0.18, 0.92));
                    *border = BorderColor(theme::MENU_ACCENT);
                    shadow.color = theme::with_alpha(theme::MENU_ACCENT, 0.32);
                }
                Interaction::None => {
                    *bg = BackgroundColor(theme::MENU_BTN_SECONDARY);
                    *border = BorderColor(theme::with_alpha(theme::MENU_ACCENT, 0.35));
                    shadow.color = Color::NONE;
                }
            }
        }
    }

    // Indicator dot clicks
    let mut direct_pick: Option<PlayerShipKind> = None;
    for (interaction, dot, _, _) in dots_q.iter() {
        if interaction.is_changed() && *interaction == Interaction::Pressed && dot.kind != selected_ship.kind {
            direct_pick = Some(dot.kind);
        }
    }

    if let Some(new_kind) = direct_pick {
        let dir = if new_kind.index() > selected_ship.kind.index() { 1.0 } else { -1.0 };
        selected_ship.kind = new_kind;
        menu_state.carousel_slide_offset = dir * 2.8;
        menu_state.carousel_yaw_kick = -dir * 0.65;
        sfx.send(SfxEvent::UiFocus);
    } else if step_dir != 0 {
        selected_ship.kind = if step_dir > 0 {
            selected_ship.kind.next()
        } else {
            selected_ship.kind.prev()
        };
        let d = step_dir as f32;
        menu_state.carousel_slide_offset = d * 2.8;
        menu_state.carousel_yaw_kick = -d * 0.65;
        sfx.send(SfxEvent::UiFocus);
    }

    // Sync carousel nameplate & indicator dots
    let cur_ship = selected_ship.kind;
    if let Ok(mut name_t) = ship_name_q.get_single_mut() {
        let target = cur_ship.name();
        if **name_t != target {
            **name_t = target.to_string();
        }
    }
    for (interaction, dot, mut node, mut bg) in dots_q.iter_mut() {
        let is_sel = dot.kind == cur_ship;
        node.width = Val::Px(if is_sel { 22.0 } else { 7.0 });
        *bg = BackgroundColor(if is_sel {
            theme::MENU_ACCENT
        } else if *interaction == Interaction::Hovered {
            theme::with_alpha(theme::MENU_ACCENT, 0.60)
        } else {
            theme::MENU_STROKE_SOFT
        });
    }

    // Primary / Secondary Nav Button hover + click + focus visuals
    let mut clicked_action: Option<TitleMenuFocus> = None;
    for (interaction, btn, _, _, _) in nav_btns.iter() {
        if !interaction.is_changed() {
            continue;
        }
        match *interaction {
            Interaction::Pressed => {
                clicked_action = Some(btn.action);
            }
            Interaction::Hovered => {
                if menu_state.focus != btn.action {
                    menu_state.focus = btn.action;
                    sfx.send(SfxEvent::UiFocus);
                }
            }
            Interaction::None => {}
        }
    }

    if let Some(action) = clicked_action {
        sfx.send(SfxEvent::UiConfirm);
        match action {
            TitleMenuFocus::StartRun => {
                start_ev.send(StartNewRunEvent);
            }
            TitleMenuFocus::Quit => {
                exit_ev.send(AppExit::Success);
            }
        }
        return;
    }

    // Apply focus styling to Start Run and Quit buttons
    let t = time.elapsed_secs();
    let pulse = 0.5 + 0.5 * (t * 3.0).sin();
    for (_, btn, mut bg, mut border, mut shadow) in nav_btns.iter_mut() {
        let is_focused = menu_state.focus == btn.action;
        match btn.action {
            TitleMenuFocus::StartRun => {
                if is_focused {
                    *bg = BackgroundColor(theme::MENU_ACCENT);
                    *border = BorderColor(Color::NONE);
                    shadow.color = theme::with_alpha(theme::MENU_ACCENT, 0.44 + 0.14 * pulse);
                    shadow.blur_radius = Val::Px(32.0 + 8.0 * pulse);
                } else {
                    *bg = BackgroundColor(theme::with_alpha(theme::MENU_ACCENT, 0.72));
                    *border = BorderColor(Color::NONE);
                    shadow.color = theme::with_alpha(theme::MENU_ACCENT, 0.16);
                    shadow.blur_radius = Val::Px(14.0);
                }
            }
            TitleMenuFocus::Quit => {
                if is_focused {
                    *bg = BackgroundColor(Color::srgba(0.065, 0.048, 0.200, 0.86));
                    *border = BorderColor(theme::MENU_ACCENT);
                    shadow.color = theme::with_alpha(theme::MENU_ACCENT, 0.25);
                    shadow.blur_radius = Val::Px(20.0);
                } else {
                    *bg = BackgroundColor(theme::MENU_BTN_SECONDARY);
                    *border = BorderColor(theme::MENU_STROKE_SOFT);
                    shadow.color = Color::NONE;
                    shadow.blur_radius = Val::Px(0.0);
                }
            }
        }
    }

    if let Ok(mut quit_col) = quit_label_q.get_single_mut() {
        *quit_col = TextColor(if menu_state.focus == TitleMenuFocus::Quit {
            theme::MENU_TEXT_STRONG
        } else {
            theme::MENU_TEXT
        });
    }
}

// ===========================================================================
// 3D SHIP GALLERY OVERLAY (UNOBSTRUCTED SHOWROOM VIEW)
// ===========================================================================
pub fn spawn_ship_gallery_ui(mut commands: Commands, selected_ship: Res<SelectedShip>) {
    let cur = selected_ship.kind;

    commands
        .spawn((
            ShipGalleryRoot,
            GlobalZIndex(100),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(22.0), Val::Px(16.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            // Top Compact Navigation Bar
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|top| {
                spawn_menu_button(
                    top,
                    TitleButton,
                    "BACK",
                    theme::TEXT_SECONDARY,
                    false,
                    false,
                );

                // Center Gallery Header Pill
                top.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(22.0), Val::Px(10.0)),
                        border: UiRect {
                            top: Val::Px(2.0),
                            bottom: Val::Px(1.0),
                            left: Val::Px(1.0),
                            right: Val::Px(1.0),
                        },
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderRadius::all(Val::Px(8.0)),
                    BorderColor(theme::with_alpha(theme::CYAN, 0.55)),
                    BackgroundColor(theme::SURFACE_PANEL),
                    card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.5), 14.0, 0.0, 4.0),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("HULL GALLERY  //  8 GEOMETRIC CHASSIS"),
                        TextFont {
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(theme::CYAN_BRIGHT),
                    ));
                });

                spawn_menu_button(
                    top,
                    StartButton,
                    "DEPLOY SHIP",
                    theme::CYAN,
                    true,
                    false,
                );
            });

            // Bottom Inspector + 8 Clickable Ship Tabs
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(1180.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)),
                    border: UiRect {
                        top: Val::Px(2.0),
                        bottom: Val::Px(1.0),
                        left: Val::Px(1.0),
                        right: Val::Px(1.0),
                    },
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                },
                BorderRadius::all(Val::Px(10.0)),
                BorderColor(theme::with_alpha(theme::CYAN, 0.52)),
                BackgroundColor(theme::SURFACE_PANEL_SOLID),
                card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.65), 22.0, 0.0, -4.0),
            ))
            .with_children(|dock| {
                // Selected Ship Detail Row
                dock.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|info| {
                    info.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(4.0)),
                            BorderColor(theme::CYAN),
                            BackgroundColor(theme::darken(theme::CYAN, 0.20, 0.90)),
                        ))
                        .with_children(|badge| {
                            badge.spawn((
                                GalleryShipIndexText,
                                Text::new(format!("{:02} / 08", cur.index() + 1)),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(theme::CYAN_BRIGHT),
                            ));
                        });

                        left.spawn((
                            GalleryShipNameText,
                            Text::new(cur.name()),
                            TextFont {
                                font_size: 20.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    info.spawn((
                        GalleryShipDescText,
                        Text::new(cur.description()),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(theme::TEXT_SECONDARY),
                    ));
                });

                // 8 Numbered Hull Selector Tabs
                dock.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|tabs| {
                    for &kind in PlayerShipKind::ALL.iter() {
                        let is_sel = kind == cur;
                        tabs.spawn((
                            GalleryShipTab { kind },
                            Button,
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(if is_sel { 2.0 } else { 1.0 })),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderRadius::all(Val::Px(5.0)),
                            BorderColor(if is_sel { theme::CYAN_BRIGHT } else { theme::BORDER_SUBTLE }),
                            BackgroundColor(if is_sel {
                                theme::darken(theme::CYAN, 0.25, 0.95)
                            } else {
                                theme::SURFACE_DEEP
                            }),
                            card_shadow(
                                if is_sel {
                                    theme::with_alpha(theme::CYAN, 0.45)
                                } else {
                                    Color::NONE
                                },
                                12.0,
                                0.0,
                                0.0,
                            ),
                        ))
                        .with_children(|tab| {
                            tab.spawn((
                                Text::new(kind.short_name()),
                                TextFont {
                                    font_size: 11.5,
                                    ..default()
                                },
                                TextColor(theme::TEXT_PRIMARY),
                            ));
                        });
                    }
                });
            });
        });
}

pub fn ship_gallery_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut selected_ship: ResMut<SelectedShip>,
    mut next_state: ResMut<NextState<GameState>>,
    mut start_ev: EventWriter<StartNewRunEvent>,
    mut menu_btns: Query<
        (
            Ref<Interaction>,
            &MenuButtonStyle,
            &mut BackgroundColor,
            &mut BorderColor,
            Option<&mut BoxShadow>,
            Option<&PulseGlow>,
            Option<&StartButton>,
            Option<&TitleButton>,
        ),
        Without<GalleryShipTab>,
    >,
    mut tabs_q: Query<
        (
            Ref<Interaction>,
            &GalleryShipTab,
            &mut Node,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut BoxShadow,
        ),
        Without<MenuButtonStyle>,
    >,
    mut text_set: ParamSet<(
        Query<&mut Text, With<GalleryShipNameText>>,
        Query<&mut Text, With<GalleryShipDescText>>,
        Query<&mut Text, With<GalleryShipIndexText>>,
    )>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::Title);
        return;
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        start_ev.send(StartNewRunEvent);
        return;
    }

    // Number keys 1..8 select directly
    let digit_keys = [
        (KeyCode::Digit1, KeyCode::Numpad1, 0),
        (KeyCode::Digit2, KeyCode::Numpad2, 1),
        (KeyCode::Digit3, KeyCode::Numpad3, 2),
        (KeyCode::Digit4, KeyCode::Numpad4, 3),
        (KeyCode::Digit5, KeyCode::Numpad5, 4),
        (KeyCode::Digit6, KeyCode::Numpad6, 5),
        (KeyCode::Digit7, KeyCode::Numpad7, 6),
        (KeyCode::Digit8, KeyCode::Numpad8, 7),
    ];
    for (d, n, idx) in digit_keys {
        if keys.just_pressed(d) || keys.just_pressed(n) {
            selected_ship.kind = PlayerShipKind::ALL[idx];
        }
    }

    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        selected_ship.kind = selected_ship.kind.prev();
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        selected_ship.kind = selected_ship.kind.next();
    } else if keys.just_pressed(KeyCode::ArrowUp)
        || keys.just_pressed(KeyCode::KeyW)
        || keys.just_pressed(KeyCode::ArrowDown)
        || keys.just_pressed(KeyCode::KeyS)
    {
        let next_idx = selected_ship.kind.index() ^ 4;
        selected_ship.kind = PlayerShipKind::ALL[next_idx];
    }

    // Top navigation buttons (Back / Deploy)
    let t = time.elapsed_secs();
    for (interaction, style, mut bg, mut border, mut shadow, pulse, is_start, is_back) in
        menu_btns.iter_mut()
    {
        if interaction.is_changed() {
            if *interaction == Interaction::Pressed {
                if is_start.is_some() {
                    start_ev.send(StartNewRunEvent);
                    return;
                } else if is_back.is_some() {
                    next_state.set(GameState::Title);
                    return;
                }
            }
            apply_button_interaction(*interaction, style, &mut bg, &mut border, shadow.as_deref_mut());
        } else if *interaction == Interaction::None {
            if let (Some(s), Some(p)) = (shadow.as_deref_mut(), pulse) {
                let wave = 0.5 + 0.5 * (t * p.speed).sin();
                s.blur_radius = Val::Px(p.min_blur + (p.max_blur - p.min_blur) * wave);
                s.color = theme::with_alpha(p.color, p.min_alpha + (p.max_alpha - p.min_alpha) * wave);
            }
        }
    }

    // 8 Ship tabs click + visual highlight
    for (interaction, tab, _, _, _, _) in tabs_q.iter() {
        if interaction.is_changed() && *interaction == Interaction::Pressed {
            selected_ship.kind = tab.kind;
        }
    }

    let cur = selected_ship.kind;
    for (interaction, tab, mut node, mut bg, mut border, mut shadow) in tabs_q.iter_mut() {
        let is_sel = tab.kind == cur;
        let is_hov = *interaction == Interaction::Hovered;
        if is_sel {
            node.border = UiRect::all(Val::Px(2.0));
            *border = BorderColor(theme::CYAN_BRIGHT);
            *bg = BackgroundColor(theme::darken(theme::CYAN, 0.26, 0.96));
            shadow.color = theme::with_alpha(theme::CYAN, 0.48);
        } else if is_hov {
            node.border = UiRect::all(Val::Px(1.5));
            *border = BorderColor(theme::with_alpha(theme::CYAN, 0.72));
            *bg = BackgroundColor(theme::SURFACE_ELEVATED);
            shadow.color = theme::with_alpha(theme::CYAN, 0.22);
        } else {
            node.border = UiRect::all(Val::Px(1.0));
            *border = BorderColor(theme::BORDER_SUBTLE);
            *bg = BackgroundColor(theme::SURFACE_DEEP);
            shadow.color = Color::NONE;
        }
    }

    if let Ok(mut name_t) = text_set.p0().get_single_mut() {
        **name_t = cur.name().to_string();
    }
    if let Ok(mut desc_t) = text_set.p1().get_single_mut() {
        **desc_t = cur.description().to_string();
    }
    if let Ok(mut idx_t) = text_set.p2().get_single_mut() {
        **idx_t = format!("{:02} / 08", cur.index() + 1);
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

// ===========================================================================
// LEVEL-UP MODAL (3 TACTICAL UPGRADE CARDS + ARSENAL CONTEXT)
// ===========================================================================
pub fn spawn_level_up_ui(
    mut commands: Commands,
    run: Res<RunData>,
    icons: Res<UpgradeIcons>,
    mut selection: ResMut<LevelUpSelection>,
    player_q: Query<&Player>,
) {
    let Ok(player) = player_q.get_single() else {
        return;
    };
    selection.focused = None;

    let weapons_snap: Vec<(WeaponKind, u32)> =
        player.weapons.iter().map(|w| (w.kind, w.level)).collect();
    let passives_snap: Vec<(PassiveKind, u32)> =
        player.passives.iter().map(|p| (p.kind, p.level)).collect();

    commands
        .spawn((
            LevelUpRoot,
            GlobalZIndex(100),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(28.0), Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(theme::SCRIM_MODAL),
        ))
        .with_children(|root| {
            // Header Block
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|hdr| {
                // Glowing Level Badge Pill
                hdr.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(16.0)),
                    BorderColor(theme::CYAN),
                    BackgroundColor(theme::darken(theme::CYAN, 0.22, 0.90)),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        Node {
                            width: Val::Px(15.0),
                            height: Val::Px(15.0),
                            ..default()
                        },
                        ImageNode::new(icons.hud_xp.clone()),
                    ));
                    pill.spawn((
                        Text::new(format!("LEVEL {:02} REACHED", run.level)),
                        TextFont {
                            font_size: 12.5,
                            ..default()
                        },
                        TextColor(theme::CYAN_BRIGHT),
                    ));
                });

                hdr.spawn((
                    Text::new("SELECT SYSTEM UPGRADE"),
                    TextFont {
                        font_size: 36.0,
                        ..default()
                    },
                    TextColor(theme::TEXT_PRIMARY),
                ));
            });

            // 3 Upgrade Cards Row
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(20.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                ..default()
            })
            .with_children(|row| {
                for (i, &choice) in run.upgrade_choices.iter().enumerate() {
                    spawn_upgrade_card(row, i, choice, player, &icons);
                }
            });

            // Current Arsenal Context Bar at Bottom
            root.spawn((
                Node {
                    margin: UiRect::top(Val::Px(4.0)),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(16.0),
                    ..default()
                },
                BorderRadius::all(Val::Px(8.0)),
                BorderColor(theme::BORDER_SUBTLE),
                BackgroundColor(theme::SURFACE_PANEL),
            ))
            .with_children(|ctx| {
                ctx.spawn((
                    Text::new("ACTIVE ARSENAL"),
                    TextFont {
                        font_size: 11.0,
                        ..default()
                    },
                    TextColor(theme::TEXT_MUTED),
                ));
                ctx.spawn((
                    Node {
                        width: Val::Px(1.0),
                        height: Val::Px(26.0),
                        ..default()
                    },
                    BackgroundColor(theme::BORDER_SUBTLE),
                ));
                spawn_loadout_tiles(ctx, &weapons_snap, &passives_snap, &icons, false, true);
            });
        });
}

fn spawn_upgrade_card(
    row: &mut ChildBuilder,
    index: usize,
    choice: UpgradeKind,
    player: &Player,
    icons: &UpgradeIcons,
) {
    match choice {
        UpgradeKind::Weapon(w) => {
            let cur = player.weapon_level(w);
            let next = cur + 1;
            let is_new = cur == 0;
            let is_overdrive_evo = next == WeaponKind::OVERDRIVE_LEVEL;
            let is_apex_evo = next == WeaponKind::APEX_LEVEL;
            let is_featured = is_new || is_overdrive_evo || is_apex_evo;
            let next_tier = WeaponKind::tier_for_level(next);
            let accent = if is_new {
                theme::CYAN_BRIGHT
            } else {
                WeaponKind::tier_color(next_tier)
            };

            let header_left = if is_new {
                "NEW WEAPON"
            } else if is_apex_evo {
                "LV.9 APEX EVOLUTION"
            } else if is_overdrive_evo {
                "LV.5 EVOLUTION"
            } else if next_tier == 1 {
                "OVERDRIVE UPGRADE"
            } else {
                "WEAPON UPGRADE"
            };
            let badge_pill: Option<&'static str> = if is_new {
                Some("NEW ARSENAL")
            } else if is_apex_evo {
                Some("APEX MAX")
            } else if is_overdrive_evo {
                Some("OVERDRIVE")
            } else {
                None
            };
            let level_label = if is_new {
                "UNLOCK // LV.1".to_string()
            } else if is_apex_evo {
                format!("LV.{}  ->  LV.{} // SOLAR GOLD", cur, next)
            } else if is_overdrive_evo {
                format!("LV.{}  ->  LV.{} // VIOLET", cur, next)
            } else {
                format!("LV.{}  ->  LV.{}", cur, next)
            };
            let action_label = if is_new {
                "EQUIP WEAPON >>"
            } else if is_apex_evo {
                "ASCEND TO APEX >>"
            } else if is_overdrive_evo {
                "EVOLVE TO OVERDRIVE >>"
            } else {
                "UPGRADE >>"
            };

            let (normal_bg, hover_bg, normal_border, hover_border, normal_shadow, hover_shadow, border_w, banner_bg) =
                if is_apex_evo {
                    (
                        Color::srgba(0.220, 0.155, 0.032, 0.98),
                        Color::srgba(0.320, 0.225, 0.048, 1.0),
                        accent,
                        Color::WHITE,
                        theme::with_alpha(accent, 0.52),
                        theme::with_alpha(accent, 0.88),
                        3.0,
                        accent,
                    )
                } else if is_overdrive_evo {
                    (
                        Color::srgba(0.165, 0.055, 0.245, 0.98),
                        Color::srgba(0.245, 0.085, 0.355, 1.0),
                        accent,
                        Color::WHITE,
                        theme::with_alpha(accent, 0.48),
                        theme::with_alpha(accent, 0.82),
                        3.0,
                        accent,
                    )
                } else if is_new {
                    (
                        Color::srgba(0.055, 0.145, 0.250, 0.98),
                        Color::srgba(0.090, 0.225, 0.370, 1.0),
                        theme::CYAN_BRIGHT,
                        Color::WHITE,
                        theme::with_alpha(theme::CYAN, 0.42),
                        theme::with_alpha(theme::CYAN_BRIGHT, 0.75),
                        3.0,
                        theme::CYAN_BRIGHT,
                    )
                } else {
                    (
                        theme::SURFACE_PANEL_SOLID,
                        theme::darken(accent, 0.22, 0.99),
                        theme::with_alpha(accent, 0.78),
                        accent,
                        Color::srgba(0.0, 0.0, 0.0, 0.48),
                        theme::with_alpha(accent, 0.50),
                        2.0,
                        accent,
                    )
                };

            let mut card_cmd = row.spawn((
                UpgradeCardButton {
                    index,
                    normal_bg,
                    hover_bg,
                    normal_border,
                    hover_border,
                    normal_shadow,
                    hover_shadow,
                },
                Button,
                Node {
                    width: Val::Px(320.0),
                    min_height: Val::Px(320.0),
                    border: UiRect::all(Val::Px(border_w)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BorderRadius::all(Val::Px(8.0)),
                BorderColor(normal_border),
                BackgroundColor(normal_bg),
                card_shadow(normal_shadow, if is_featured { 24.0 } else { 16.0 }, 0.0, 6.0),
            ));

            if is_featured {
                card_cmd.insert((
                    NewWeaponCardPulse { color: accent },
                    Outline {
                        width: Val::Px(3.5),
                        offset: Val::Px(3.0),
                        color: theme::with_alpha(accent, 0.80),
                    },
                ));
            }

            card_cmd.with_children(|card| {
                // Solid Neon Header Ribbon
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderRadius {
                        top_left: Val::Px(5.0),
                        top_right: Val::Px(5.0),
                        bottom_left: Val::ZERO,
                        bottom_right: Val::ZERO,
                    },
                    BackgroundColor(banner_bg),
                ))
                .with_children(|banner| {
                    banner.spawn((
                        Text::new(header_left),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(theme::TEXT_ON_NEON),
                    ));
                    if let Some(pill_text) = badge_pill {
                        banner
                            .spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(4.0)),
                                BackgroundColor(theme::TEXT_ON_NEON),
                            ))
                            .with_children(|pill| {
                                pill.spawn((
                                    Text::new(pill_text),
                                    TextFont {
                                        font_size: 10.5,
                                        ..default()
                                    },
                                    TextColor(accent),
                                ));
                            });
                    } else {
                        banner.spawn((
                            Text::new(w.shape_tag()),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.03, 0.10, 0.16)),
                        ));
                    }
                });

                // Card Body
                card.spawn(Node {
                    flex_grow: 1.0,
                    padding: UiRect::all(Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(16.0),
                    ..default()
                })
                .with_children(|body| {
                    body.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|top| {
                        // Icon + Title + 9-Level Evolution Pips
                        top.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn((
                                Node {
                                    width: Val::Px(70.0),
                                    height: Val::Px(70.0),
                                    min_width: Val::Px(70.0),
                                    min_height: Val::Px(70.0),
                                    border: UiRect::all(Val::Px(2.0)),
                                    padding: UiRect::all(Val::Px(3.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(6.0)),
                                BorderColor(accent),
                                BackgroundColor(theme::SURFACE_DEEP),
                            ))
                            .with_children(|ib| {
                                ib.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    ImageNode::new(icons.for_upgrade(choice)),
                                ));
                            });

                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::FlexStart,
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn((
                                    Text::new(w.name()),
                                    TextFont {
                                        font_size: 19.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                                col.spawn((
                                    Text::new(level_label),
                                    TextFont {
                                        font_size: 11.5,
                                        ..default()
                                    },
                                    TextColor(accent),
                                ));
                                spawn_weapon_level_pips(col, cur, true, 13.0, 6.0, 3.0, 3.5);
                            });
                        });

                        // Recessed Description Well
                        top.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                            BorderColor(theme::with_alpha(accent, 0.28)),
                            BackgroundColor(theme::SURFACE_DEEP),
                        ))
                        .with_children(|desc_box| {
                            desc_box.spawn((
                                Text::new(w.description(next)),
                                TextFont {
                                    font_size: 14.2,
                                    ..default()
                                },
                                TextColor(theme::TEXT_PRIMARY),
                            ));
                        });
                    });

                    // Action Footer
                    body.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                            border: UiRect::all(Val::Px(if is_featured { 1.5 } else { 1.0 })),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(5.0)),
                        BorderColor(if is_featured {
                            accent
                        } else {
                            theme::with_alpha(accent, 0.48)
                        }),
                        BackgroundColor(if is_featured {
                            accent
                        } else {
                            theme::darken(accent, 0.18, 0.72)
                        }),
                    ))
                    .with_children(|footer| {
                        footer.spawn((
                            Text::new(action_label),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(if is_featured {
                                theme::TEXT_ON_NEON
                            } else {
                                accent
                            }),
                        ));
                    });
                });
            });
        }

        UpgradeKind::Passive(_) | UpgradeKind::HealBurst => {
            let (header_left, header_right, title, level_label, desc, accent, cur_lvl, max_lvl, footer_label) =
                match choice {
                    UpgradeKind::Passive(p) => {
                        let cur = player.passive_level(p);
                        (
                            "PASSIVE MODULE",
                            "SYSTEM",
                            p.name().to_string(),
                            format!("RANK {}  ->  {}", cur, cur + 1),
                            p.description().to_string(),
                            p.color(),
                            Some(cur),
                            PassiveKind::MAX_LEVEL,
                            "INSTALL MODULE >>",
                        )
                    }
                    UpgradeKind::HealBurst => (
                        "EMERGENCY UTILITY",
                        "REPAIR",
                        "NANO HULL REPAIR".to_string(),
                        "+50 HP INSTANT".to_string(),
                        "Restores +50 Hull Integrity immediately.".to_string(),
                        theme::EMERALD,
                        None,
                        0,
                        "REPAIR HULL >>",
                    ),
                    UpgradeKind::Weapon(_) => unreachable!(),
                };

            let normal_bg = theme::SURFACE_PANEL_SOLID;
            let hover_bg = theme::darken(accent, 0.16, 0.98);
            let normal_border = theme::with_alpha(accent, 0.68);
            let hover_border = accent;
            let normal_shadow = Color::srgba(0.0, 0.0, 0.0, 0.48);
            let hover_shadow = theme::with_alpha(accent, 0.46);

            row.spawn((
                UpgradeCardButton {
                    index,
                    normal_bg,
                    hover_bg,
                    normal_border,
                    hover_border,
                    normal_shadow,
                    hover_shadow,
                },
                Button,
                Node {
                    width: Val::Px(320.0),
                    min_height: Val::Px(320.0),
                    border: UiRect::all(Val::Px(2.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BorderRadius::all(Val::Px(10.0)),
                BorderColor(normal_border),
                BackgroundColor(normal_bg),
                card_shadow(normal_shadow, 16.0, 0.0, 6.0),
            ))
            .with_children(|card| {
                // Dark Tinted Header Strip with Accent Left Pip
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                        border: UiRect::bottom(Val::Px(1.0)),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderRadius {
                        top_left: Val::Px(8.0),
                        top_right: Val::Px(8.0),
                        bottom_left: Val::ZERO,
                        bottom_right: Val::ZERO,
                    },
                    BorderColor(theme::with_alpha(accent, 0.35)),
                    BackgroundColor(theme::darken(accent, 0.13, 0.94)),
                ))
                .with_children(|banner| {
                    banner
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                Node {
                                    width: Val::Px(6.0),
                                    height: Val::Px(6.0),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(3.0)),
                                BackgroundColor(accent),
                            ));
                            left.spawn((
                                Text::new(header_left),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(accent),
                            ));
                        });
                    banner.spawn((
                        Text::new(header_right),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(theme::TEXT_MUTED),
                    ));
                });

                // Card Body
                card.spawn(Node {
                    flex_grow: 1.0,
                    padding: UiRect::all(Val::Px(18.0)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(16.0),
                    ..default()
                })
                .with_children(|body| {
                    body.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|top| {
                        // Circular Medallion + Title + Rank Pips
                        top.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn((
                                Node {
                                    width: Val::Px(70.0),
                                    height: Val::Px(70.0),
                                    min_width: Val::Px(70.0),
                                    min_height: Val::Px(70.0),
                                    border: UiRect::all(Val::Px(2.0)),
                                    padding: UiRect::all(Val::Px(3.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(35.0)),
                                BorderColor(accent),
                                BackgroundColor(theme::SURFACE_DEEP),
                            ))
                            .with_children(|ib| {
                                ib.spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    ImageNode::new(icons.for_upgrade(choice)),
                                ));
                            });

                            hdr.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::FlexStart,
                                row_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn((
                                    Text::new(title),
                                    TextFont {
                                        font_size: 18.5,
                                        ..default()
                                    },
                                    TextColor(theme::TEXT_PRIMARY),
                                ));
                                col.spawn((
                                    Text::new(level_label),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(accent),
                                ));
                                if let Some(cur) = cur_lvl {
                                    spawn_level_pips(
                                        col,
                                        cur,
                                        max_lvl,
                                        true,
                                        accent,
                                        Color::WHITE,
                                        theme::with_alpha(accent, 0.18),
                                        22.0,
                                        6.0,
                                        5.0,
                                    );
                                }
                            });
                        });

                        // Recessed Description Well
                        top.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                            BorderColor(theme::with_alpha(accent, 0.24)),
                            BackgroundColor(theme::SURFACE_DEEP),
                        ))
                        .with_children(|desc_box| {
                            desc_box.spawn((
                                Text::new(desc),
                                TextFont {
                                    font_size: 14.5,
                                    ..default()
                                },
                                TextColor(theme::TEXT_PRIMARY),
                            ));
                        });
                    });

                    // Action Footer
                    body.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(6.0)),
                        BorderColor(theme::with_alpha(accent, 0.42)),
                        BackgroundColor(theme::darken(accent, 0.14, 0.65)),
                    ))
                    .with_children(|footer| {
                        footer.spawn((
                            Text::new(footer_label),
                            TextFont {
                                font_size: 12.5,
                                ..default()
                            },
                            TextColor(accent),
                        ));
                    });
                });
            });
        }
    }
}

pub fn level_up_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<LevelUpSelection>,
    mut select_ev: EventWriter<SelectUpgradeEvent>,
    mut cards_q: Query<(
        Ref<Interaction>,
        &UpgradeCardButton,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut BoxShadow,
    )>,
    mut new_pulse_q: Query<(&mut Outline, &NewWeaponCardPulse)>,
) {
    // Animate outer neon halo pulse on NEW WEAPON & LV.5 / LV.9 EVOLUTION cards
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 5.0).sin();
    for (mut outline, card_pulse) in new_pulse_q.iter_mut() {
        outline.width = Val::Px(3.0 + pulse * 2.5);
        outline.offset = Val::Px(2.5 + pulse * 1.5);
        let c = card_pulse.color.to_srgba();
        outline.color = Color::srgba(
            (c.red + pulse * 0.15).min(1.0),
            (c.green + pulse * 0.15).min(1.0),
            (c.blue + pulse * 0.15).min(1.0),
            0.45 + pulse * 0.48,
        );
    }

    // Instant hotkeys [1], [2], [3]
    if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::Numpad1) {
        select_ev.send(SelectUpgradeEvent(0));
        return;
    }
    if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::Numpad2) {
        select_ev.send(SelectUpgradeEvent(1));
        return;
    }
    if keys.just_pressed(KeyCode::Digit3) || keys.just_pressed(KeyCode::Numpad3) {
        select_ev.send(SelectUpgradeEvent(2));
        return;
    }

    // Keyboard card navigation (Left/Right or A/D + Enter)
    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        selection.focused = Some(match selection.focused {
            Some(idx) => (idx + 2) % 3,
            None => 0,
        });
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        selection.focused = Some(match selection.focused {
            Some(idx) => (idx + 1) % 3,
            None => 0,
        });
    }

    if keys.just_pressed(KeyCode::Enter) {
        if let Some(idx) = selection.focused {
            select_ev.send(SelectUpgradeEvent(idx));
            return;
        }
    }

    // Mouse interaction (only reacts on change so keyboard focus doesn't fight a stationary cursor)
    for (interaction, card, _, _, _) in cards_q.iter() {
        if !interaction.is_changed() {
            continue;
        }
        match *interaction {
            Interaction::Pressed => {
                select_ev.send(SelectUpgradeEvent(card.index));
                return;
            }
            Interaction::Hovered => {
                selection.focused = Some(card.index);
            }
            Interaction::None => {
                if selection.focused == Some(card.index) {
                    selection.focused = None;
                }
            }
        }
    }

    for (_, card, mut bg, mut border, mut shadow) in cards_q.iter_mut() {
        let highlighted = selection.focused == Some(card.index);
        if highlighted {
            *bg = BackgroundColor(card.hover_bg);
            *border = BorderColor(card.hover_border);
            shadow.color = card.hover_shadow;
            shadow.blur_radius = Val::Px(26.0);
        } else {
            *bg = BackgroundColor(card.normal_bg);
            *border = BorderColor(card.normal_border);
            shadow.color = card.normal_shadow;
            shadow.blur_radius = Val::Px(16.0);
        }
    }
}

// ===========================================================================
// PAUSE OVERLAY (TACTICAL COMMAND CENTER)
// ===========================================================================
pub fn spawn_pause_ui(
    mut commands: Commands,
    run: Res<RunData>,
    icons: Res<UpgradeIcons>,
    player_q: Query<&Player>,
) {
    let mins = (run.elapsed as u32) / 60;
    let secs = (run.elapsed as u32) % 60;
    let player_opt = player_q.get_single().ok();

    commands
        .spawn((
            PauseRoot,
            GlobalZIndex(100),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(theme::SCRIM_MODAL),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(540.0),
                    padding: UiRect::axes(Val::Px(30.0), Val::Px(26.0)),
                    border: UiRect {
                        top: Val::Px(3.0),
                        left: Val::Px(1.5),
                        right: Val::Px(1.5),
                        bottom: Val::Px(1.5),
                    },
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(18.0),
                    ..default()
                },
                BorderRadius::all(Val::Px(10.0)),
                BorderColor(theme::with_alpha(theme::CYAN, 0.62)),
                BackgroundColor(theme::SURFACE_PANEL_SOLID),
                card_shadow(Color::srgba(0.0, 0.0, 0.0, 0.72), 32.0, 2.0, 10.0),
            ))
            .with_children(|modal| {
                // Header
                modal
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("// SIMULATION SUSPENDED //"),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(theme::TEXT_MUTED),
                        ));
                        hdr.spawn((
                            Text::new("SYSTEM PAUSED"),
                            TextFont {
                                font_size: 38.0,
                                ..default()
                            },
                            TextColor(theme::CYAN),
                        ));
                    });

                // 4-Tile Telemetry Row
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|stats| {
                        spawn_stat_tile(stats, "TIME", format!("{:02}:{:02}", mins, secs), None, theme::TEXT_PRIMARY);
                        spawn_stat_tile(stats, "WAVE", format!("{:02}", run.wave_index.max(1)), None, theme::CYAN);
                        spawn_stat_tile(stats, "LEVEL", format!("{:02}", run.level), None, theme::CYAN_BRIGHT);
                        spawn_stat_tile(stats, "PURGED", format!("{}", run.kills), None, theme::MAGENTA);
                    });

                // Live Pilot Modifiers + Active Loadout
                if let Some(player) = player_opt {
                    let dmg_pct = (player.damage_mult * 100.0).round() as i32;
                    let cdr_pct = ((1.0 - player.cooldown_mult) * 100.0).round().max(0.0) as i32;
                    let weapons_snap: Vec<(WeaponKind, u32)> =
                        player.weapons.iter().map(|w| (w.kind, w.level)).collect();
                    let passives_snap: Vec<(PassiveKind, u32)> =
                        player.passives.iter().map(|p| (p.kind, p.level)).collect();

                    // Compact Stat Chips
                    modal
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderRadius::all(Val::Px(6.0)),
                            BorderColor(theme::BORDER_SUBTLE),
                            BackgroundColor(theme::SURFACE_DEEP),
                        ))
                        .with_children(|chips| {
                            for (lbl, val, col) in [
                                ("DMG", format!("{}%", dmg_pct), theme::CRIMSON_BRIGHT),
                                ("HASTE", format!("-{}% CD", cdr_pct), theme::AMBER),
                                ("SPEED", format!("{:.1}", player.move_speed), theme::CYAN_BRIGHT),
                                ("MAGNET", format!("{:.1}m", player.pickup_radius), Color::srgb(0.78, 0.56, 1.0)),
                            ] {
                                chips
                                    .spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(5.0),
                                        ..default()
                                    })
                                    .with_children(|c| {
                                        c.spawn((
                                            Text::new(lbl),
                                            TextFont { font_size: 10.5, ..default() },
                                            TextColor(theme::TEXT_MUTED),
                                        ));
                                        c.spawn((
                                            Text::new(val),
                                            TextFont { font_size: 12.5, ..default() },
                                            TextColor(col),
                                        ));
                                    });
                            }
                        });

                    // Loadout Icon Strip
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|sec| {
                            sec.spawn((
                                Text::new("EQUIPPED LOADOUT"),
                                TextFont { font_size: 10.5, ..default() },
                                TextColor(theme::TEXT_MUTED),
                            ));
                            spawn_loadout_tiles(sec, &weapons_snap, &passives_snap, &icons, false, true);
                        });
                }

                // Action Buttons
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|actions| {
                        spawn_menu_button(
                            actions,
                            ResumeButton,
                            "RESUME RUN",
                            theme::CYAN,
                            true,
                            true,
                        );

                        actions
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    ..default()
                                })
                                .with_children(|slot| {
                                    spawn_menu_button(
                                        slot,
                                        RestartButton,
                                        "RESTART",
                                        theme::MAGENTA,
                                        false,
                                        true,
                                    );
                                });
                                row.spawn(Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    ..default()
                                })
                                .with_children(|slot| {
                                    spawn_menu_button(
                                        slot,
                                        TitleButton,
                                        "TITLE SCREEN",
                                        theme::TEXT_SECONDARY,
                                        false,
                                        true,
                                    );
                                });
                            });
                    });
            });
        });
}

pub fn pause_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut start_ev: EventWriter<StartNewRunEvent>,
    mut title_ev: EventWriter<ReturnToTitleEvent>,
    mut btns_q: Query<(
        Ref<Interaction>,
        &MenuButtonStyle,
        &mut BackgroundColor,
        &mut BorderColor,
        Option<&mut BoxShadow>,
        Option<&PulseGlow>,
        Option<&ResumeButton>,
        Option<&RestartButton>,
        Option<&TitleButton>,
    )>,
) {
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        next_state.set(GameState::Playing);
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        start_ev.send(StartNewRunEvent);
        return;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        title_ev.send(ReturnToTitleEvent);
        return;
    }

    let t = time.elapsed_secs();
    for (interaction, style, mut bg, mut border, mut shadow, pulse, is_resume, is_restart, is_title) in
        btns_q.iter_mut()
    {
        if interaction.is_changed() {
            apply_button_interaction(*interaction, style, &mut bg, &mut border, shadow.as_deref_mut());
            if *interaction == Interaction::Pressed {
                if is_resume.is_some() {
                    next_state.set(GameState::Playing);
                } else if is_restart.is_some() {
                    start_ev.send(StartNewRunEvent);
                } else if is_title.is_some() {
                    title_ev.send(ReturnToTitleEvent);
                }
            }
        } else if *interaction == Interaction::None {
            if let (Some(s), Some(p)) = (shadow.as_deref_mut(), pulse) {
                let wave = 0.5 + 0.5 * (t * p.speed).sin();
                s.blur_radius = Val::Px(p.min_blur + (p.max_blur - p.min_blur) * wave);
                s.color = theme::with_alpha(p.color, p.min_alpha + (p.max_alpha - p.min_alpha) * wave);
            }
        }
    }
}

pub fn playing_pause_toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        next_state.set(GameState::Paused);
    }
}

// ===========================================================================
// GAME OVER SCREEN (POST-MORTEM DEBRIEF)
// ===========================================================================
pub fn spawn_game_over_ui(
    mut commands: Commands,
    run: Res<RunData>,
    icons: Res<UpgradeIcons>,
    player_q: Query<&Player>,
) {
    let mins = (run.elapsed as u32) / 60;
    let secs = (run.elapsed as u32) % 60;
    let b_mins = (run.best_time as u32) / 60;
    let b_secs = (run.best_time as u32) % 60;

    let new_time_record = run.elapsed > 0.0 && run.elapsed >= run.best_time;
    let new_kill_record = run.kills > 0 && run.kills >= run.best_kills;
    let is_new_record = new_time_record || new_kill_record;

    commands
        .spawn((
            GameOverRoot,
            GlobalZIndex(100),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(theme::SCRIM_MODAL),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(600.0),
                    padding: UiRect::axes(Val::Px(32.0), Val::Px(28.0)),
                    border: UiRect {
                        top: Val::Px(3.0),
                        left: Val::Px(1.5),
                        right: Val::Px(1.5),
                        bottom: Val::Px(1.5),
                    },
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(18.0),
                    ..default()
                },
                BorderRadius::all(Val::Px(10.0)),
                BorderColor(theme::with_alpha(theme::CRIMSON, 0.72)),
                BackgroundColor(theme::SURFACE_PANEL_SOLID),
                card_shadow(theme::with_alpha(theme::CRIMSON, 0.28), 34.0, 2.0, 10.0),
            ))
            .with_children(|modal| {
                // Header
                modal
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new("// CRITICAL HULL FAILURE //"),
                            TextFont {
                                font_size: 11.5,
                                ..default()
                            },
                            TextColor(theme::CRIMSON_BRIGHT),
                        ));
                        hdr.spawn((
                            Text::new("CORE SHATTERED"),
                            TextFont {
                                font_size: 48.0,
                                ..default()
                            },
                            TextColor(theme::CRIMSON),
                        ));

                        if is_new_record {
                            hdr.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(3.5)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(12.0)),
                                BorderColor(theme::AMBER),
                                BackgroundColor(theme::darken(theme::AMBER, 0.22, 0.90)),
                            ))
                            .with_children(|badge| {
                                badge.spawn((
                                    Text::new("NEW PERSONAL RECORD"),
                                    TextFont {
                                        font_size: 11.5,
                                        ..default()
                                    },
                                    TextColor(theme::AMBER),
                                ));
                            });
                        }
                    });

                // 4-Tile Telemetry Grid
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|grid| {
                        spawn_stat_tile(
                            grid,
                            "SURVIVAL",
                            format!("{:02}:{:02}", mins, secs),
                            Some(format!("BEST {:02}:{:02}", b_mins, b_secs)),
                            theme::TEXT_PRIMARY,
                        );
                        spawn_stat_tile(
                            grid,
                            "PURGED",
                            format!("{}", run.kills),
                            Some(format!("BEST {}", run.best_kills)),
                            theme::MAGENTA,
                        );
                        spawn_stat_tile(
                            grid,
                            "LEVEL",
                            format!("{:02}", run.level),
                            Some(format!("WAVE {:02}", run.wave_index.max(1))),
                            theme::CYAN,
                        );
                        spawn_stat_tile(
                            grid,
                            "BOSSES",
                            format!("{}", run.bosses_defeated),
                            Some("DREADNOUGHTS".to_string()),
                            theme::AMBER,
                        );
                    });

                // Final Build Showcase
                if let Ok(player) = player_q.get_single() {
                    let weapons_snap: Vec<(WeaponKind, u32)> =
                        player.weapons.iter().map(|w| (w.kind, w.level)).collect();
                    let passives_snap: Vec<(PassiveKind, u32)> =
                        player.passives.iter().map(|p| (p.kind, p.level)).collect();

                    modal
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(8.0)),
                            BorderColor(theme::BORDER_SUBTLE),
                            BackgroundColor(theme::SURFACE_DEEP),
                        ))
                        .with_children(|build| {
                            build.spawn((
                                Text::new("FINAL ARSENAL CONFIGURATION"),
                                TextFont {
                                    font_size: 10.5,
                                    ..default()
                                },
                                TextColor(theme::TEXT_MUTED),
                            ));
                            spawn_loadout_tiles(build, &weapons_snap, &passives_snap, &icons, false, false);
                        });
                }

                // Action Buttons
                modal
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|actions| {
                        actions
                            .spawn(Node {
                                flex_grow: 1.35,
                                flex_basis: Val::Px(0.0),
                                ..default()
                            })
                            .with_children(|slot| {
                                spawn_menu_button(
                                    slot,
                                    RestartButton,
                                    "REBOOT GRID",
                                    theme::CYAN,
                                    true,
                                    true,
                                );
                            });
                        actions
                            .spawn(Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                ..default()
                            })
                            .with_children(|slot| {
                                spawn_menu_button(
                                    slot,
                                    TitleButton,
                                    "TITLE SCREEN",
                                    theme::TEXT_SECONDARY,
                                    false,
                                    true,
                                );
                            });
                    });
            });
        });
}

pub fn game_over_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut start_ev: EventWriter<StartNewRunEvent>,
    mut title_ev: EventWriter<ReturnToTitleEvent>,
    mut btns_q: Query<(
        Ref<Interaction>,
        &MenuButtonStyle,
        &mut BackgroundColor,
        &mut BorderColor,
        Option<&mut BoxShadow>,
        Option<&PulseGlow>,
        Option<&RestartButton>,
        Option<&TitleButton>,
    )>,
) {
    if keys.just_pressed(KeyCode::KeyR)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::Space)
    {
        start_ev.send(StartNewRunEvent);
        return;
    }
    if keys.just_pressed(KeyCode::KeyT) || keys.just_pressed(KeyCode::Escape) {
        title_ev.send(ReturnToTitleEvent);
        return;
    }

    let t = time.elapsed_secs();
    for (interaction, style, mut bg, mut border, mut shadow, pulse, is_restart, is_title) in
        btns_q.iter_mut()
    {
        if interaction.is_changed() {
            apply_button_interaction(*interaction, style, &mut bg, &mut border, shadow.as_deref_mut());
            if *interaction == Interaction::Pressed {
                if is_restart.is_some() {
                    start_ev.send(StartNewRunEvent);
                } else if is_title.is_some() {
                    title_ev.send(ReturnToTitleEvent);
                }
            }
        } else if *interaction == Interaction::None {
            if let (Some(s), Some(p)) = (shadow.as_deref_mut(), pulse) {
                let wave = 0.5 + 0.5 * (t * p.speed).sin();
                s.blur_radius = Val::Px(p.min_blur + (p.max_blur - p.min_blur) * wave);
                s.color = theme::with_alpha(p.color, p.min_alpha + (p.max_alpha - p.min_alpha) * wave);
            }
        }
    }
}
