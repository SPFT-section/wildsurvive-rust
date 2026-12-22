use crate::animals::Animal;
use crate::building::{clear_structures, place_piece, BuildPiece, CampfireLight, Structure};
use crate::player::{
    craft, eat_best, use_bandage, Actions, Equipment, Inventory, Message, PlayerMarker,
    PlayerState, RecipeId, Stats, RECIPES,
};
use crate::textures::SharedAssets;
use crate::world::{terrain_height, Colliders, DayCycle, Rng, Stump, WarmthPoints, Weather};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Mode {
    #[default]
    Menu,
    Playing,
    Paused,
    GameOver,
}
#[derive(Clone, Copy, PartialEq)]
pub enum PanelKind {
    Bag,
    Build,
    Craft,
    Help,
}

#[derive(Resource, Default)]
pub struct GameScreen {
    pub mode: Mode,
    pub panel: Option<PanelKind>,
    pub needs_rebuild: bool,
}

#[derive(Clone, Copy)]
pub enum Cmd {
    Start,
    Resume,
    Restart,
    ToMenu,
    PauseBtn,
    OpenBag,
    OpenBuild,
    OpenCraft,
    OpenHelp,
    ClosePanel,
    Jump,
    Attack,
    Interact,
    EatBest,
    UseBandage,
    ToggleTorch,
    Craft(RecipeId),
    Place(BuildPiece),
}

#[derive(Component)]
pub struct PanelCmd(pub Cmd);
#[derive(Component)]
pub struct MenuRoot;
#[derive(Component)]
pub struct HudRoot;
#[derive(Component)]
pub struct PauseRoot;
#[derive(Component)]
pub struct GameOverRoot;
#[derive(Component)]
pub struct PanelRoot;
#[derive(Component)]
pub struct HudStatsText;
#[derive(Component)]
pub struct HudMsgText;
#[derive(Component)]
pub struct GameOverText;

fn text_bundle(text: impl Into<String>, size: f32, color: Color, justify: JustifyText) -> TextBundle {
    TextBundle::from_section(
        text,
        TextStyle {
            font_size: size,
            color,
            ..default()
        },
    )
    .with_text_justify(justify)
}

fn ui_button(parent: &mut ChildBuilder, label: &str, cmd: Cmd, w: f32, h: f32, fs: f32, bg: Color) {
    parent
        .spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(w),
                    height: Val::Px(h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                background_color: BackgroundColor(bg),
                ..default()
            },
            PanelCmd(cmd),
        ))
        .with_children(|c| {
            c.spawn(text_bundle(label.to_string(), fs, Color::WHITE, JustifyText::Center));
        });
}

fn abs_fill() -> Style {
    Style {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        top: Val::Px(0.0),
        bottom: Val::Px(0.0),
        ..default()
    }
}

pub fn setup_ui(mut commands: Commands) {
    // Main menu
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..abs_fill()
                },
                background_color: BackgroundColor(Color::srgba(0.01, 0.045, 0.02, 0.68)),
                ..default()
            },
            MenuRoot,
        ))
        .with_children(|p| {
            p.spawn(text_bundle("🌲 WILDSURVIVE 3D", 42.0, Color::srgb(0.75, 0.95, 0.65), JustifyText::Center));
            p.spawn(text_bundle("เอาชีวิตรอดในป่า — หาของ ล่าสัตว์ สร้างบ้าน อยู่ให้รอดหลายวัน", 16.0, Color::WHITE, JustifyText::Center));
            ui_button(p, "▶ เริ่มเอาชีวิตรอด", Cmd::Start, 260.0, 64.0, 24.0, Color::srgba(0.13, 0.42, 0.18, 0.95));
            ui_button(p, "วิธีเล่น", Cmd::OpenHelp, 200.0, 52.0, 19.0, Color::srgba(0.22, 0.28, 0.34, 0.95));
            p.spawn(text_bundle("มือถือ: จอยซ้าย + ลากขวาหมุนกล้อง + ปุ่มสัมผัส", 14.0, Color::srgb(0.8, 0.85, 0.9), JustifyText::Center));
        });

    // HUD
    commands
        .spawn((
            NodeBundle {
                style: abs_fill(),
                visibility: Visibility::Hidden,
                ..default()
            },
            HudRoot,
        ))
        .with_children(|p| {
            p.spawn((
                TextBundle {
                    text: Text::from_section(
                        "เลือด 100 หิว 85 น้ำ 85 พลังงาน 100",
                        TextStyle { font_size: 17.0, color: Color::WHITE, ..default() },
                    ),
                    style: Style {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.0),
                        top: Val::Px(10.0),
                        ..default()
                    },
                    ..default()
                },
                HudStatsText,
            ));
            p.spawn((
                TextBundle {
                    text: Text::from_section(
                        "",
                        TextStyle { font_size: 16.0, color: Color::srgb(1.0, 0.9, 0.45), ..default() },
                    ),
                    style: Style {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.0),
                        top: Val::Px(72.0),
                        max_width: Val::Px(420.0),
                        ..default()
                    },
                    ..default()
                },
                HudMsgText,
            ));
            // crosshair
            p.spawn(TextBundle {
                text: Text::from_section(
                    "+",
                    TextStyle { font_size: 24.0, color: Color::srgba(1.0, 1.0, 1.0, 0.85), ..default() },
                ),
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(49.4),
                    top: Val::Percent(45.0),
                    ..default()
                },
                ..default()
            });
            // top-right menu buttons
            p.spawn(NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    right: Val::Px(10.0),
                    top: Val::Px(10.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                },
                ..default()
            })
            .with_children(|c| {
                ui_button(c, "🎒 กระเป๋า", Cmd::OpenBag, 104.0, 44.0, 16.0, Color::srgba(0.16, 0.2, 0.24, 0.9));
                ui_button(c, "🔨 สร้างบ้าน", Cmd::OpenBuild, 104.0, 44.0, 16.0, Color::srgba(0.16, 0.2, 0.24, 0.9));
                ui_button(c, "⚒ คราฟต์", Cmd::OpenCraft, 104.0, 44.0, 16.0, Color::srgba(0.16, 0.2, 0.24, 0.9));
                ui_button(c, "⏸ หยุดเกม", Cmd::PauseBtn, 104.0, 44.0, 16.0, Color::srgba(0.16, 0.2, 0.24, 0.9));
            });
            // action buttons bottom-right
            p.spawn(NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    right: Val::Px(12.0),
                    bottom: Val::Px(20.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                },
                ..default()
            })
            .with_children(|c| {
                ui_button(c, "⚔ โจมตี/ตัด", Cmd::Attack, 118.0, 58.0, 18.0, Color::srgba(0.55, 0.16, 0.12, 0.92));
                ui_button(c, "✋ เก็บ/ใช้", Cmd::Interact, 118.0, 58.0, 18.0, Color::srgba(0.14, 0.36, 0.2, 0.92));
                ui_button(c, "⬆ กระโดด", Cmd::Jump, 118.0, 52.0, 18.0, Color::srgba(0.2, 0.22, 0.3, 0.92));
            });
            // joystick hint
            p.spawn(TextBundle {
                text: Text::from_section(
                    "🕹 ซ้าย: จอยเดิน | ขวา: ลากหมุนกล้อง",
                    TextStyle { font_size: 14.0, color: Color::srgba(1.0, 1.0, 1.0, 0.75), ..default() },
                ),
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(14.0),
                    bottom: Val::Px(14.0),
                    ..default()
                },
                ..default()
            });
        });

    // Pause overlay
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..abs_fill()
                },
                background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.72)),
                visibility: Visibility::Hidden,
                ..default()
            },
            PauseRoot,
        ))
        .with_children(|p| {
            p.spawn(text_bundle("⏸ หยุดเกม", 34.0, Color::WHITE, JustifyText::Center));
            ui_button(p, "▶ เล่นต่อ", Cmd::Resume, 220.0, 58.0, 21.0, Color::srgba(0.13, 0.42, 0.18, 0.95));
            ui_button(p, "↻ เริ่มใหม่", Cmd::Restart, 220.0, 54.0, 19.0, Color::srgba(0.4, 0.3, 0.12, 0.95));
            ui_button(p, "🏠 เมนูหลัก", Cmd::ToMenu, 220.0, 54.0, 19.0, Color::srgba(0.22, 0.28, 0.34, 0.95));
        });

    // Game over overlay
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..abs_fill()
                },
                background_color: BackgroundColor(Color::srgba(0.09, 0.0, 0.0, 0.78)),
                visibility: Visibility::Hidden,
                ..default()
            },
            GameOverRoot,
        ))
        .with_children(|p| {
            p.spawn(text_bundle("💀 คุณไม่รอดในป่า", 36.0, Color::srgb(1.0, 0.55, 0.45), JustifyText::Center));
            p.spawn((
                text_bundle("รอดมาได้ 1 วัน", 20.0, Color::WHITE, JustifyText::Center),
                GameOverText,
            ));
            ui_button(p, "↻ ลองอีกครั้ง", Cmd::Restart, 240.0, 60.0, 21.0, Color::srgba(0.13, 0.42, 0.18, 0.95));
            ui_button(p, "🏠 เมนูหลัก", Cmd::ToMenu, 220.0, 54.0, 19.0, Color::srgba(0.22, 0.28, 0.34, 0.95));
        });

    // Dynamic panel (children rebuilt on open)
    commands.spawn((
        NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                left: Val::Px(14.0),
                right: Val::Px(14.0),
                top: Val::Px(64.0),
                bottom: Val::Px(96.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.03, 0.06, 0.04, 0.92)),
            visibility: Visibility::Hidden,
            ..default()
        },
        PanelRoot,
    ));
}

pub fn screen_sync(
    screen: Res<GameScreen>,
    mut menu: Query<&mut Visibility, (With<MenuRoot>, Without<HudRoot>, Without<PauseRoot>, Without<GameOverRoot>, Without<PanelRoot>)>,
    mut hud: Query<&mut Visibility, (With<HudRoot>, Without<MenuRoot>, Without<PauseRoot>, Without<GameOverRoot>, Without<PanelRoot>)>,
    mut pause: Query<&mut Visibility, (With<PauseRoot>, Without<MenuRoot>, Without<HudRoot>, Without<GameOverRoot>, Without<PanelRoot>)>,
    mut over: Query<&mut Visibility, (With<GameOverRoot>, Without<MenuRoot>, Without<HudRoot>, Without<PauseRoot>, Without<PanelRoot>)>,
    mut panel: Query<&mut Visibility, (With<PanelRoot>, Without<MenuRoot>, Without<HudRoot>, Without<PauseRoot>, Without<GameOverRoot>)>,
) {
    if let Ok(mut v) = menu.get_single_mut() {
        *v = if screen.mode == Mode::Menu { Visibility::Visible } else { Visibility::Hidden };
    }
    if let Ok(mut v) = hud.get_single_mut() {
        *v = if screen.mode == Mode::Menu { Visibility::Hidden } else { Visibility::Visible };
    }
    if let Ok(mut v) = pause.get_single_mut() {
        *v = if screen.mode == Mode::Paused { Visibility::Visible } else { Visibility::Hidden };
    }
    if let Ok(mut v) = over.get_single_mut() {
        *v = if screen.mode == Mode::GameOver { Visibility::Visible } else { Visibility::Hidden };
    }
    if let Ok(mut v) = panel.get_single_mut() {
        *v = if screen.panel.is_some() { Visibility::Visible } else { Visibility::Hidden };
    }
}

fn panel_text(commands: &mut Commands, pid: Entity, text: String, size: f32, color: Color) {
    let e = commands
        .spawn((
            TextBundle {
                text: Text::from_section(text, TextStyle { font_size: size, color, ..default() }),
                style: Style {
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
                ..default()
            },
        ))
        .id();
    commands.entity(pid).push_children(&[e]);
}

fn panel_button(commands: &mut Commands, pid: Entity, label: String, cmd: Cmd, h: f32, fs: f32, bg: Color) {
    let e = commands
        .spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Px(h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                background_color: BackgroundColor(bg),
                ..default()
            },
            PanelCmd(cmd),
        ))
        .with_children(|c| {
            c.spawn(text_bundle(label, fs, Color::WHITE, JustifyText::Center));
        })
        .id();
    commands.entity(pid).push_children(&[e]);
}

fn cost_str(costs: &[(crate::player::ItemId, u32)]) -> String {
    costs
        .iter()
        .map(|(i, n)| format!("{} x{}", i.name(), n))
        .collect::<Vec<_>>()
        .join(" + ")
}

#[allow(clippy::too_many_arguments)]
pub fn panel_build_system(
    mut commands: Commands,
    mut screen: ResMut<GameScreen>,
    panel_root: Query<Entity, With<PanelRoot>>,
    inv: Res<Inventory>,
    equip: Res<Equipment>,
    stats: Res<Stats>,
) {
    if !screen.needs_rebuild {
        return;
    }
    screen.needs_rebuild = false;
    let Ok(pid) = panel_root.get_single() else { return };
    commands.entity(pid).despawn_descendants();
    let Some(kind) = screen.panel else { return };
    let btn_bg = Color::srgba(0.17, 0.34, 0.2, 0.95);
    let close_bg = Color::srgba(0.4, 0.22, 0.16, 0.95);
    match kind {
        PanelKind::Bag => {
            panel_text(&mut commands, pid, "🎒 กระเป๋าของคุณ".into(), 24.0, Color::srgb(0.75, 0.95, 0.65));
            let mut body = format!(
                "น้ำหนัก {:.1} / {:.0} กก.{} | วันนี้กิน: แคลอรี {:.0} โปรตีน {:.0}\nอุปกรณ์: {}\n",
                inv.weight(),
                equip.capacity(),
                if inv.weight() > equip.capacity() * 0.95 { " (หนักเกิน! วิ่งช้า)" } else { "" },
                stats.calories,
                stats.protein,
                match equip.tool {
                    Some(t) => format!("{} (ทน {:.0})", t.name(), equip.tool_dur),
                    None => "มือเปล่า".to_string(),
                },
            );
            if equip.armor {
                body.push_str("เกราะหนัง ✓  •  ");
            }
            if equip.backpack {
                body.push_str("เป้ ✓  •  ");
            }
            if equip.has_torch {
                body.push_str(if equip.torch_on { "คบไฟ: เปิดอยู่" } else { "คบไฟ: ปิดอยู่" });
            }
            body.push('\n');
            for id in crate::player::ItemId::ALL {
                let n = inv.count(id);
                if n > 0 {
                    body.push_str(&format!("• {} x{}  ({:.1} กก.)\n", id.name(), n, id.weight() * n as f32));
                }
            }
            if inv.counts.is_empty() {
                body.push_str("ว่างเปล่า — ไปตัดไม้/ขุดหิน/เก็บเบอร์รี่ก่อนนะ\n");
            }
            panel_text(&mut commands, pid, body, 16.0, Color::WHITE);
            panel_button(&mut commands, pid, "🍗 กินอาหารที่ดีที่สุด".into(), Cmd::EatBest, 50.0, 18.0, btn_bg);
            panel_button(&mut commands, pid, "🩹 ใช้ผ้าพันแผล (+35 เลือด)".into(), Cmd::UseBandage, 50.0, 18.0, btn_bg);
            if equip.has_torch {
                let label = if equip.torch_on { "🔥 ปิดคบไฟ" } else { "🔥 เปิดคบไฟ" };
                panel_button(&mut commands, pid, label.into(), Cmd::ToggleTorch, 50.0, 18.0, btn_bg);
            }
        }
        PanelKind::Build => {
            panel_text(&mut commands, pid, "🔨 สร้างบ้าน (วางชิ้นส่วนหน้าตัว 3m)".into(), 23.0, Color::srgb(0.75, 0.95, 0.65));
            for piece in BuildPiece::ALL {
                let afford = inv.can_afford(piece.costs());
                let bg = if afford { btn_bg } else { Color::srgba(0.25, 0.25, 0.27, 0.95) };
                panel_button(
                    &mut commands,
                    pid,
                    format!("{} — {}", piece.name(), cost_str(piece.costs())),
                    Cmd::Place(piece),
                    52.0,
                    17.0,
                    bg,
                );
            }
            panel_text(&mut commands, pid, "วางตามลำดับ: ฐานพื้น → ผนัง → หลังคา (+ประตู/รั้ว) | ผนัง&รั้วชนตัวได้ ประตูเดินผ่านได้ กองไฟปรุงเนื้อ+ผิงไฟ".into(), 14.0, Color::srgb(0.8, 0.85, 0.9));
        }
        PanelKind::Craft => {
            panel_text(&mut commands, pid, "⚒ คราฟต์อุปกรณ์/ของใช้".into(), 24.0, Color::srgb(0.75, 0.95, 0.65));
            for r in RECIPES {
                let afford = inv.can_afford(r.costs);
                let bg = if afford { btn_bg } else { Color::srgba(0.25, 0.25, 0.27, 0.95) };
                panel_button(
                    &mut commands,
                    pid,
                    format!("{} ({}) — {}", r.name, cost_str(r.costs), r.desc),
                    Cmd::Craft(r.id),
                    52.0,
                    15.0,
                    bg,
                );
            }
        }
        PanelKind::Help => {
            panel_text(
                &mut commands,
                pid,
                "วิธีเล่น\n• เดิน: จอยซ้าย (ดันสุด = วิ่ง) | หมุนกล้อง: ลากขวา\n• โจมตี/ตัด/ขุด: ปุ่มโจมตี (มองต้นไม้/หิน/สัตว์)\n• เก็บ/ใช้: ปุ่มเก็บของ (พุ่มเบอร์รี่ เห็ด บ่อน้ำ กองไฟ)\n• กินอาหาร/ใช้ผ้าพันแผล: กระเป๋า\n• คราฟต์: เมนูคราฟต์ | สร้างบ้าน: เมนูสร้างบ้าน\n• รักษาตัว: อิ่ม+น้ำพอ เลือดจะฟื้น กองไฟช่วยตอนฝน/หนาว\n• เดสก์ท็อป: WASD ลูกศรหมุน Space กระโดด E ใช้ F โจมตี B สร้าง I กระเป๋า Esc หยุด\n\nเป้าหมาย: อยู่รอดให้ได้หลายวันที่สุด!".into(),
                16.0,
                Color::WHITE,
            );
        }
    }
    panel_button(&mut commands, pid, "✖ ปิด".into(), Cmd::ClosePanel, 50.0, 18.0, close_bg);
}

pub fn hud_update_system(
    screen: Res<GameScreen>,
    stats: Res<Stats>,
    inv: Res<Inventory>,
    equip: Res<Equipment>,
    msg: Res<Message>,
    day: Res<DayCycle>,
    weather: Res<Weather>,
    mut texts: ParamSet<'_, '_, (Query<&mut Text, With<HudStatsText>>, Query<&mut Text, With<HudMsgText>>, Query<&mut Text, With<GameOverText>>) >,
) {
    let weather_str = if weather.raining { "🌧 ฝนตก" } else if day.is_day() { "☀️ กลางวัน" } else { "🌙 กลางคืน" };
    if let Ok(mut t) = texts.p0().get_single_mut() {
        if let Some(s) = t.sections.first_mut() {
            s.value = format!(
                "❤️ {:.0} | 🍗 {:.0} | 💧 {:.0} | ⚡ {:.0}\n🎒 {:.1}/{:.0}กก. | 📅 วันที่ {} | {} {}",
                stats.health,
                stats.hunger,
                stats.thirst,
                stats.energy,
                inv.weight(),
                equip.capacity(),
                day.day,
                weather_str,
                match equip.tool {
                    Some(t) => format!("| {} {:.0}", t.name(), equip.tool_dur),
                    None => "| มือเปล่า".to_string(),
                },
            );
        }
    }
    if let Ok(mut t) = texts.p1().get_single_mut() {
        if let Some(s) = t.sections.first_mut() {
            s.value = if msg.t > 0.0 && screen.mode == Mode::Playing {
                msg.text.clone()
            } else {
                String::new()
            };
        }
    }
    if let Ok(mut t) = texts.p2().get_single_mut() {
        if let Some(s) = t.sections.first_mut() {
            s.value = format!("เอาชีวิตรอดมาได้ {} วัน", day.day);
        }
    }
}

#[derive(SystemParam)]
pub struct UiResources<'w> {
    pub stats: ResMut<'w, Stats>,
    pub inv: ResMut<'w, Inventory>,
    pub equip: ResMut<'w, Equipment>,
    pub msg: ResMut<'w, Message>,
    pub rng: ResMut<'w, Rng>,
    pub state: ResMut<'w, PlayerState>,
    pub day: ResMut<'w, DayCycle>,
    pub weather: ResMut<'w, Weather>,
    pub colliders: ResMut<'w, Colliders>,
    pub warmth: ResMut<'w, WarmthPoints>,
}

#[allow(clippy::type_complexity)]
pub fn button_handler(
    mut commands: Commands,
    assets: Res<SharedAssets>,
    mut interactions: Query<(&PanelCmd, &Interaction), Changed<Interaction>>,
    mut screen: ResMut<GameScreen>,
    mut actions: ResMut<Actions>,
    mut res: UiResources,
    mut player_tf: Query<&mut Transform, With<PlayerMarker>>,
    structures: Query<Entity, With<Structure>>,
    lights: Query<Entity, With<CampfireLight>>,
    mut animals: Query<(&mut Animal, &mut Transform), Without<PlayerMarker>>,
    mut stumps: Query<&mut Stump>,
) {
    let player_pos = player_tf.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    let yaw = res.state.yaw;
    for (cmd_comp, interaction) in &mut interactions {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match cmd_comp.0 {
            Cmd::Start | Cmd::Restart => {
                *res.stats = Stats::default();
                *res.inv = Inventory::default();
                res.inv.add(crate::player::ItemId::Berries, 2);
                *res.equip = Equipment::default();
                *res.day = DayCycle::default();
                *res.weather = Weather::default();
                res.state.yaw = 0.0;
                res.state.pitch = 0.0;
                res.state.vy = 0.0;
                res.state.swing = 0.0;
                res.state.move_x = 0.0;
                res.state.move_y = 0.0;
                res.state.move_mag = 0.0;
                clear_structures(&mut commands, &structures, &lights, &mut res.colliders, &mut res.warmth);
                for mut st in &mut stumps {
                    st.timer = 0.0;
                }
                let spawn = Vec3::new(0.0, terrain_height(0.0, 6.0), 6.0);
                if let Ok(mut tf) = player_tf.get_single_mut() {
                    tf.translation = spawn;
                    tf.rotation = Quat::IDENTITY;
                }
                for (mut a, mut tf) in &mut animals {
                    let y_off = if a.kind == crate::animals::AnimalKind::Bird { 7.0 } else { 0.0 };
                    let ang = res.rng.next_f32() * std::f32::consts::TAU;
                    let r = res.rng.range(14.0, 46.0);
                    let px = ang.cos() * r;
                    let pz = ang.sin() * r;
                    let pos = Vec3::new(px, terrain_height(px, pz) + y_off, pz);
                    a.home = pos;
                    a.target = pos;
                    a.hp = a.max_hp;
                    a.dead = false;
                    a.dead_t = 0.0;
                    tf.translation = pos;
                    tf.scale = Vec3::ONE;
                }
                res.msg.say("เริ่มเอาชีวิตรอด! ตัดไม้ ขุดหิน หาเบอร์รี่กินก่อนค่ำ");
                screen.mode = Mode::Playing;
                screen.panel = None;
                screen.needs_rebuild = true;
            }
            Cmd::Resume => {
                screen.mode = Mode::Playing;
            }
            Cmd::ToMenu => {
                screen.mode = Mode::Menu;
                screen.panel = None;
                screen.needs_rebuild = true;
            }
            Cmd::PauseBtn => {
                if screen.mode == Mode::Playing {
                    screen.mode = Mode::Paused;
                }
            }
            Cmd::OpenBag => {
                screen.panel = if screen.panel == Some(PanelKind::Bag) { None } else { Some(PanelKind::Bag) };
                screen.needs_rebuild = true;
            }
            Cmd::OpenBuild => {
                screen.panel = if screen.panel == Some(PanelKind::Build) { None } else { Some(PanelKind::Build) };
                screen.needs_rebuild = true;
            }
            Cmd::OpenCraft => {
                screen.panel = if screen.panel == Some(PanelKind::Craft) { None } else { Some(PanelKind::Craft) };
                screen.needs_rebuild = true;
            }
            Cmd::OpenHelp => {
                screen.panel = Some(PanelKind::Help);
                screen.needs_rebuild = true;
            }
            Cmd::ClosePanel => {
                screen.panel = None;
                screen.needs_rebuild = true;
            }
            Cmd::Jump => actions.jump = true,
            Cmd::Attack => actions.attack = true,
            Cmd::Interact => actions.interact = true,
            Cmd::EatBest => {
                eat_best(&mut res.stats, &mut res.inv, &mut res.msg, &mut res.rng);
                screen.needs_rebuild = true;
            }
            Cmd::UseBandage => {
                use_bandage(&mut res.stats, &mut res.inv, &mut res.msg);
                screen.needs_rebuild = true;
            }
            Cmd::ToggleTorch => {
                if res.equip.has_torch {
                    res.equip.torch_on = !res.equip.torch_on;
                    res.msg.say(if res.equip.torch_on { "เปิดคบไฟ" } else { "ปิดคบไฟ" });
                } else {
                    res.msg.say("ยังไม่มีคบไฟ — คราฟต์ก่อน (ไม้ 1 ใบไม้ 1)");
                }
                screen.needs_rebuild = true;
            }
            Cmd::Craft(id) => {
                craft(id, &mut res.inv, &mut res.equip, &mut res.msg);
                screen.needs_rebuild = true;
            }
            Cmd::Place(piece) => {
                place_piece(
                    &mut commands, &assets, piece, player_pos, yaw, &mut res.inv, &mut res.colliders, &mut res.warmth, &mut res.msg,
                );
                screen.needs_rebuild = true;
            }
        }
    }
}
