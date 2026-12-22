use crate::animals::{Animal, AnimalKind};
use crate::textures::SharedAssets;
use crate::ui::{GameScreen, Mode, PanelKind};
use crate::world::{
    terrain_height, BushPlant, Colliders, Mushroom, MushroomRespawns, RockPart, Rng, Stump, StumpKind,
    TreePart, WarmthPoints, Weather,
};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::collections::HashMap;

// ---------- Items / inventory / equipment ----------
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ItemId {
    Wood,
    Stone,
    Leaves,
    Berries,
    Mushroom,
    RawMeat,
    CookedMeat,
    Hide,
    Bandage,
}
impl ItemId {
    pub fn name(&self) -> &'static str {
        match self {
            ItemId::Wood => "ไม้",
            ItemId::Stone => "หิน",
            ItemId::Leaves => "ใบไม้/เส้นใย",
            ItemId::Berries => "ผลเบอร์รี่",
            ItemId::Mushroom => "เห็ด",
            ItemId::RawMeat => "เนื้อดิบ",
            ItemId::CookedMeat => "เนื้อสุก",
            ItemId::Hide => "หนังสัตว์",
            ItemId::Bandage => "ผ้าพันแผล",
        }
    }
    pub fn weight(&self) -> f32 {
        match self {
            ItemId::Wood => 0.5,
            ItemId::Stone => 0.7,
            ItemId::Leaves => 0.1,
            ItemId::Berries => 0.2,
            ItemId::Mushroom => 0.2,
            ItemId::RawMeat => 0.6,
            ItemId::CookedMeat => 0.5,
            ItemId::Hide => 0.4,
            ItemId::Bandage => 0.1,
        }
    }
    pub const ALL: [ItemId; 9] = [
        ItemId::Wood,
        ItemId::Stone,
        ItemId::Leaves,
        ItemId::Berries,
        ItemId::Mushroom,
        ItemId::RawMeat,
        ItemId::CookedMeat,
        ItemId::Hide,
        ItemId::Bandage,
    ];
}

#[derive(Resource, Default)]
pub struct Inventory {
    pub counts: HashMap<ItemId, u32>,
}
impl Inventory {
    pub fn count(&self, id: ItemId) -> u32 {
        self.counts.get(&id).copied().unwrap_or(0)
    }
    pub fn add(&mut self, id: ItemId, n: u32) {
        *self.counts.entry(id).or_insert(0) += n;
    }
    pub fn remove(&mut self, id: ItemId, n: u32) -> bool {
        let c = self.count(id);
        if c < n {
            return false;
        }
        if c == n {
            self.counts.remove(&id);
        } else {
            self.counts.insert(id, c - n);
        }
        true
    }
    pub fn can_afford(&self, costs: &[(ItemId, u32)]) -> bool {
        costs.iter().all(|(id, n)| self.count(*id) >= *n)
    }
    pub fn weight(&self) -> f32 {
        self.counts.iter().map(|(id, n)| id.weight() * *n as f32).sum()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ToolKind {
    Knife,
    Axe,
    Spear,
}
impl ToolKind {
    pub fn name(&self) -> &'static str {
        match self {
            ToolKind::Knife => "มีดหิน",
            ToolKind::Axe => "ขวานหิน",
            ToolKind::Spear => "หอกไม้",
        }
    }
    pub fn damage(&self) -> f32 {
        match self {
            ToolKind::Knife => 4.0,
            ToolKind::Axe => 6.0,
            ToolKind::Spear => 8.0,
        }
    }
    pub fn harvest(&self) -> f32 {
        match self {
            ToolKind::Knife => 2.0,
            ToolKind::Axe => 4.0,
            ToolKind::Spear => 2.0,
        }
    }
    pub fn max_durability(&self) -> f32 {
        match self {
            ToolKind::Knife => 45.0,
            ToolKind::Axe => 65.0,
            ToolKind::Spear => 85.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct Equipment {
    pub tool: Option<ToolKind>,
    pub tool_dur: f32,
    pub armor: bool,
    pub backpack: bool,
    pub has_torch: bool,
    pub torch_on: bool,
}
impl Equipment {
    pub fn capacity(&self) -> f32 {
        if self.backpack {
            50.0
        } else {
            30.0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RecipeId {
    Knife,
    Axe,
    Spear,
    Bandage,
    Backpack,
    Armor,
    Torch,
}
pub struct Recipe {
    pub id: RecipeId,
    pub name: &'static str,
    pub costs: &'static [(ItemId, u32)],
    pub desc: &'static str,
}
pub const RECIPES: &[Recipe] = &[
    Recipe { id: RecipeId::Knife, name: "มีดหิน", costs: &[(ItemId::Wood, 1), (ItemId::Stone, 1)], desc: "ดาเมจ 4 ทน 45" },
    Recipe { id: RecipeId::Axe, name: "ขวานหิน", costs: &[(ItemId::Wood, 2), (ItemId::Stone, 2)], desc: "ตัดไม้เก่ง ดาเมจ 6" },
    Recipe { id: RecipeId::Spear, name: "หอกไม้", costs: &[(ItemId::Wood, 3), (ItemId::Leaves, 1)], desc: "ดาเมจ 8 ระยะดี" },
    Recipe { id: RecipeId::Bandage, name: "ผ้าพันแผล", costs: &[(ItemId::Leaves, 2)], desc: "ฟื้นเลือด 35" },
    Recipe { id: RecipeId::Backpack, name: "เป้สะพาย", costs: &[(ItemId::Leaves, 4), (ItemId::Wood, 2)], desc: "จุ 30→50 กก." },
    Recipe { id: RecipeId::Armor, name: "เกราะหนัง", costs: &[(ItemId::Hide, 2), (ItemId::Leaves, 2)], desc: "ลดดาเมจ 40%" },
    Recipe { id: RecipeId::Torch, name: "คบไฟ", costs: &[(ItemId::Wood, 1), (ItemId::Leaves, 1)], desc: "แสงสว่างตอนกลางคืน" },
];

pub fn craft(id: RecipeId, inv: &mut Inventory, equip: &mut Equipment, msg: &mut Message) -> bool {
    let Some(recipe) = RECIPES.iter().find(|r| r.id == id) else {
        return false;
    };
    if !inv.can_afford(recipe.costs) {
        msg.say("ทรัพยากรไม่พอสำหรับสูตรนี้ครับ");
        return false;
    }
    for (item, n) in recipe.costs {
        inv.remove(*item, *n);
    }
    match id {
        RecipeId::Knife => {
            equip.tool = Some(ToolKind::Knife);
            equip.tool_dur = ToolKind::Knife.max_durability();
        }
        RecipeId::Axe => {
            equip.tool = Some(ToolKind::Axe);
            equip.tool_dur = ToolKind::Axe.max_durability();
        }
        RecipeId::Spear => {
            equip.tool = Some(ToolKind::Spear);
            equip.tool_dur = ToolKind::Spear.max_durability();
        }
        RecipeId::Bandage => inv.add(ItemId::Bandage, 1),
        RecipeId::Backpack => equip.backpack = true,
        RecipeId::Armor => equip.armor = true,
        RecipeId::Torch => equip.has_torch = true,
    }
    msg.say(format!("คราฟต์สำเร็จ: {}", recipe.name));
    true
}

// ---------- Stats / state ----------
#[derive(Resource)]
pub struct Stats {
    pub health: f32,
    pub hunger: f32,
    pub thirst: f32,
    pub energy: f32,
    pub calories: f32,
    pub protein: f32,
}
impl Default for Stats {
    fn default() -> Self {
        Self {
            health: 100.0,
            hunger: 85.0,
            thirst: 85.0,
            energy: 100.0,
            calories: 0.0,
            protein: 0.0,
        }
    }
}

#[derive(Resource)]
pub struct Message {
    pub text: String,
    pub t: f32,
}
impl Default for Message {
    fn default() -> Self {
        Self {
            text: String::new(),
            t: 0.0,
        }
    }
}
impl Message {
    pub fn say(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.t = 3.5;
    }
}

#[derive(Resource, Default)]
pub struct PlayerState {
    pub yaw: f32,
    pub pitch: f32,
    pub vy: f32,
    pub grounded: bool,
    pub move_x: f32,
    pub move_y: f32,
    pub move_mag: f32,
    pub sprinting: bool,
    pub swing: f32,
    pub bob_t: f32,
}

#[derive(Resource, Default)]
pub struct Actions {
    pub jump: bool,
    pub attack: bool,
    pub interact: bool,
}
impl Actions {
    pub fn take_jump(&mut self) -> bool {
        std::mem::replace(&mut self.jump, false)
    }
    pub fn take_attack(&mut self) -> bool {
        std::mem::replace(&mut self.attack, false)
    }
    pub fn take_interact(&mut self) -> bool {
        std::mem::replace(&mut self.interact, false)
    }
}

#[derive(Resource, Default)]
pub struct TouchState {
    pub joy_id: Option<u64>,
    pub joy_origin: Vec2,
    pub joy_vec: Vec2,
    pub look_id: Option<u64>,
    pub look_last: Vec2,
}

#[derive(Component)]
pub struct PlayerMarker;
#[derive(Component)]
pub struct TorchLight;
#[derive(Component)]
pub struct ToolView {
    pub kind: ToolKind,
}

pub fn forward2(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}
pub fn right2(yaw: f32) -> Vec2 {
    Vec2::new(yaw.cos(), -yaw.sin())
}

pub fn damage_player(stats: &mut Stats, equip: &Equipment, amount: f32, msg: &mut Message, reason: &str) {
    let reduced = if equip.armor { amount * 0.6 } else { amount };
    stats.health = (stats.health - reduced).max(0.0);
    msg.say(reason);
}

pub fn eat_best(stats: &mut Stats, inv: &mut Inventory, msg: &mut Message, rng: &mut Rng) {
    let eat_one = |inv: &mut Inventory, id: ItemId| inv.remove(id, 1);
    if eat_one(inv, ItemId::CookedMeat) {
        stats.hunger = (stats.hunger + 45.0).min(100.0);
        stats.calories += 420.0;
        stats.protein += 35.0;
        msg.say("กินเนื้อสุก +45 อิ่ม (แคลอรี 420 โปรตีน 35)");
    } else if eat_one(inv, ItemId::Berries) {
        stats.hunger = (stats.hunger + 14.0).min(100.0);
        stats.thirst = (stats.thirst + 6.0).min(100.0);
        stats.calories += 90.0;
        stats.protein += 2.0;
        msg.say("กินผลเบอร์รี่ +14 อิ่ม");
    } else if eat_one(inv, ItemId::RawMeat) {
        stats.hunger = (stats.hunger + 26.0).min(100.0);
        stats.thirst = (stats.thirst - 6.0).max(0.0);
        stats.calories += 260.0;
        stats.protein += 22.0;
        if rng.next_f32() < 0.25 {
            stats.hunger = (stats.hunger - 12.0).max(0.0);
            msg.say("เนื้อดิบ! ท้องเสีย อิ่มลดลง");
        } else {
            msg.say("กินเนื้อดิบ +26 อิ่ม (เสี่ยงท้องเสีย)");
        }
    } else if eat_one(inv, ItemId::Mushroom) {
        stats.hunger = (stats.hunger + 9.0).min(100.0);
        stats.calories += 50.0;
        msg.say("กินเห็ด +9 อิ่ม");
    } else {
        msg.say("ไม่มีอาหารในกระเป๋า");
    }
}

pub fn use_bandage(stats: &mut Stats, inv: &mut Inventory, msg: &mut Message) {
    if inv.count(ItemId::Bandage) == 0 {
        msg.say("ไม่มีผ้าพันแผล (คราฟต์จากใบไม้ 2)");
    } else if stats.health >= 99.0 {
        msg.say("เลือดเต็มแล้ว");
    } else {
        inv.remove(ItemId::Bandage, 1);
        stats.health = (stats.health + 35.0).min(100.0);
        msg.say("ใช้ผ้าพันแผล ฟื้นเลือด +35");
    }
}

// ---------- Setup ----------
pub fn setup_player(mut commands: Commands, assets: Res<SharedAssets>) {
    let spawn = Vec3::new(0.0, terrain_height(0.0, 6.0), 6.0);
    commands.spawn((PlayerMarker, Transform::from_translation(spawn)));

    let eye = spawn + Vec3::new(0.0, 1.62, 0.0);
    let camera = commands
        .spawn((
            Camera3dBundle {
                transform: Transform::from_translation(eye).looking_at(eye + Vec3::NEG_Z, Vec3::Y),
                ..default()
            },
            bevy::pbr::FogSettings {
                color: Color::srgb(0.52, 0.72, 0.90),
                falloff: bevy::pbr::FogFalloff::Linear { start: 30.0, end: 115.0 },
                ..default()
            },
        ))
        .id();

    // First-person tool viewmodels (one holder per tool kind, toggled by visibility)
    let mut holders: Vec<Entity> = Vec::new();
    for kind in [ToolKind::Knife, ToolKind::Axe, ToolKind::Spear] {
        let holder = commands
            .spawn((
                Transform::from_xyz(0.34, -0.34, -0.75)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.35, 0.25, -0.35)),
                ToolView { kind },
                Visibility::Hidden,
                GlobalTransform::default(),
            ))
            .id();
        holders.push(holder);
        let handle = commands
            .spawn(PbrBundle {
                mesh: assets.cylinder.clone(),
                material: assets.mats.wood.clone(),
                transform: Transform::from_xyz(0.0, 0.0, 0.0)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.5, 0.0, 0.0))
                    .with_scale(match kind {
                        ToolKind::Knife => Vec3::new(0.05, 0.26, 0.05),
                        ToolKind::Axe => Vec3::new(0.06, 0.5, 0.06),
                        ToolKind::Spear => Vec3::new(0.045, 0.85, 0.045),
                    }),
                ..default()
            })
            .id();
        commands.entity(holder).push_children(&[handle]);
        let head = commands
            .spawn(PbrBundle {
                mesh: assets.cuboid.clone(),
                material: match kind {
                    ToolKind::Spear => assets.mats.wood.clone(),
                    _ => assets.mats.steel.clone(),
                },
                transform: Transform::from_xyz(0.0, 0.24, -0.06).with_scale(match kind {
                    ToolKind::Knife => Vec3::new(0.045, 0.2, 0.02),
                    ToolKind::Axe => Vec3::new(0.2, 0.13, 0.045),
                    ToolKind::Spear => Vec3::new(0.07, 0.1, 0.07),
                }),
                ..default()
            })
            .id();
        commands.entity(holder).push_children(&[head]);
    }
    commands.entity(camera).push_children(&holders);

    commands.spawn((
        PointLight {
            color: Color::srgba(1.0, 0.62, 0.28, 1.0),
            intensity: 0.0,
            range: 11.0,
            ..default()
        },
        Transform::from_translation(eye),
        TorchLight,
    ));
}

// ---------- Input ----------
#[allow(clippy::too_many_arguments)]
pub fn input_system(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut touches: EventReader<TouchInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ui_screen: ResMut<GameScreen>,
    mut state: ResMut<PlayerState>,
    mut touch: ResMut<TouchState>,
    mut actions: ResMut<Actions>,
) {
    if ui_screen.mode != Mode::Playing {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    let mut mx = 0.0f32;
    let mut my = 0.0f32;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        my += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        my -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        mx += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        mx -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        state.yaw += 1.9 * dt;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        state.yaw -= 1.9 * dt;
    }
    if keys.just_pressed(KeyCode::Space) {
        actions.jump = true;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        actions.interact = true;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        actions.attack = true;
    }
    if keys.just_pressed(KeyCode::KeyB) {
        ui_screen.panel = Some(PanelKind::Build);
        ui_screen.needs_rebuild = true;
    }
    if keys.just_pressed(KeyCode::KeyI) || keys.just_pressed(KeyCode::Tab) {
        ui_screen.panel = Some(PanelKind::Bag);
        ui_screen.needs_rebuild = true;
    }
    if keys.just_pressed(KeyCode::Escape) {
        ui_screen.mode = Mode::Paused;
    }

    let Ok(window) = windows.get_single() else {
        state.move_x = mx;
        state.move_y = my;
        return;
    };
    let w = window.width().max(1.0);
    let h = window.height().max(1.0);
    let mut joy_active = false;
    for t in touches.read() {
        match t.phase {
            TouchPhase::Started => {
                if touch.joy_id.is_none() && t.position.x < w * 0.42 && t.position.y > h * 0.42 {
                    touch.joy_id = Some(t.id);
                    touch.joy_origin = t.position;
                    touch.joy_vec = Vec2::ZERO;
                } else if touch.look_id.is_none() && t.position.x > w * 0.42 && t.position.y < h * 0.58 {
                    touch.look_id = Some(t.id);
                    touch.look_last = t.position;
                }
            }
            TouchPhase::Moved => {
                if touch.joy_id == Some(t.id) {
                    let d = t.position - touch.joy_origin;
                    let len = d.length();
                    let clamped = if len > 70.0 { d * (70.0 / len) } else { d };
                    touch.joy_vec = clamped / 70.0;
                    joy_active = true;
                } else if touch.look_id == Some(t.id) {
                    let d = t.position - touch.look_last;
                    touch.look_last = t.position;
                    if ui_screen.panel.is_none() {
                        state.yaw -= d.x * 0.0048;
                        state.pitch = (state.pitch - d.y * 0.0048).clamp(-1.3, 1.3);
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if touch.joy_id == Some(t.id) {
                    touch.joy_id = None;
                    touch.joy_vec = Vec2::ZERO;
                }
                if touch.look_id == Some(t.id) {
                    touch.look_id = None;
                }
            }
        }
    }
    if touch.joy_id.is_some() {
        joy_active = true;
    }
    if joy_active {
        mx = touch.joy_vec.x;
        my = -touch.joy_vec.y;
    }
    state.move_x = mx;
    state.move_y = my;
    let mag = Vec2::new(mx, my).length().min(1.0);
    state.move_mag = mag;
    let sprint_key = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    state.sprinting = (sprint_key || mag > 0.92) && my > 0.1;
}

// ---------- Movement / camera ----------
#[allow(clippy::too_many_arguments)]
pub fn move_player(
    time: Res<Time>,
    screen: Res<GameScreen>,
    mut state: ResMut<PlayerState>,
    stats: Res<Stats>,
    inv: Res<Inventory>,
    equip: Res<Equipment>,
    colliders: Res<Colliders>,
    mut actions: ResMut<Actions>,
    mut player: Query<&mut Transform, With<PlayerMarker>>,
    mut camera: Query<&mut Transform, (With<Camera3d>, Without<PlayerMarker>)>,
) {
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    let Ok(mut tf) = player.get_single_mut() else { return };
    let Ok(mut cam) = camera.get_single_mut() else { return };

    let weight = inv.weight();
    let cap = equip.capacity();
    let encumbered = weight > cap * 0.95;
    let can_sprint = state.sprinting && !encumbered && stats.hunger > 12.0 && stats.energy > 5.0;
    state.sprinting = can_sprint && state.move_mag > 0.1;
    let speed = (if state.sprinting { 6.6 } else { 4.3 }) * if encumbered { 0.65 } else { 1.0 };

    let fwd = forward2(state.yaw);
    let right = right2(state.yaw);
    let wish2 = fwd * state.move_y + right * state.move_x;
    let wish = Vec3::new(wish2.x, 0.0, wish2.y);
    let wish_len = wish.length();
    if wish_len > 0.01 {
        let dir = wish / wish_len.max(1.0);
        let amt = wish_len.min(1.0) * speed * dt;
        tf.translation += dir * amt;
    }

    if actions.take_jump() && state.grounded {
        state.vy = 5.2;
        state.grounded = false;
    }
    state.vy -= 12.0 * dt;
    tf.translation.y += state.vy * dt;
    let ground = terrain_height(tf.translation.x, tf.translation.z);
    if tf.translation.y <= ground {
        tf.translation.y = ground;
        state.vy = 0.0;
        state.grounded = true;
    }

    // World bounds
    let flat = Vec2::new(tf.translation.x, tf.translation.z);
    let dist = flat.length();
    if dist > 56.0 {
        let s = 56.0 / dist;
        tf.translation.x *= s;
        tf.translation.z *= s;
    }

    // Circle collisions (trees / rocks)
    let pr = 0.35;
    for c in &colliders.circles {
        if c.r <= 0.0 {
            continue;
        }
        let p = Vec2::new(tf.translation.x, tf.translation.z);
        let d = p - c.pos;
        let min_d = c.r + pr;
        let len = d.length();
        if len < min_d {
            let push = if len < 0.001 { Vec2::new(1.0, 0.0) } else { d / len };
            let np = c.pos + push * min_d;
            tf.translation.x = np.x;
            tf.translation.z = np.y;
        }
    }
    // Box collisions (walls / fences)
    for b in &colliders.boxes {
        let p = Vec2::new(tf.translation.x, tf.translation.z);
        let minx = b.min.x - pr;
        let maxx = b.max.x + pr;
        let minz = b.min.y - pr;
        let maxz = b.max.y + pr;
        if p.x > minx && p.x < maxx && p.y > minz && p.y < maxz {
            let dl = p.x - minx;
            let dr = maxx - p.x;
            let dn = p.y - minz;
            let df = maxz - p.y;
            let m = dl.min(dr).min(dn).min(df);
            let np = if m == dl {
                Vec2::new(minx, p.y)
            } else if m == dr {
                Vec2::new(maxx, p.y)
            } else if m == dn {
                Vec2::new(p.x, minz)
            } else {
                Vec2::new(p.x, maxz)
            };
            tf.translation.x = np.x;
            tf.translation.z = np.y;
        }
    }

    if state.grounded && wish_len > 0.1 {
        state.bob_t += dt * (if state.sprinting { 11.0 } else { 8.0 });
    }
    state.swing = (state.swing - dt * 3.0).max(0.0);
    let bob = (state.bob_t * 2.0).sin() * 0.05 * state.move_mag.min(1.0);
    let swing_roll = -(state.swing * std::f32::consts::PI).sin() * 0.12;
    *cam = Transform::from_translation(tf.translation + Vec3::new(0.0, 1.62 + bob, 0.0))
        .with_rotation(Quat::from_euler(EulerRot::YXZ, state.pitch, state.yaw, swing_roll));
}

// ---------- Survival drain ----------
#[allow(clippy::too_many_arguments)]
pub fn survival_tick(
    time: Res<Time>,
    mut ui_screen: ResMut<GameScreen>,
    mut stats: ResMut<Stats>,
    state: Res<PlayerState>,
    weather: Res<Weather>,
    warmth: Res<WarmthPoints>,
    player: Query<&Transform, With<PlayerMarker>>,
    mut msg: ResMut<Message>,
) {
    if msg.t > 0.0 {
        msg.t -= time.delta_seconds();
    }
    if ui_screen.mode != Mode::Playing || ui_screen.panel.is_some() {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    let moving = state.move_mag > 0.1;
    let activity = if state.sprinting {
        1.6
    } else if moving {
        1.25
    } else {
        0.8
    };
    let pos = player.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
    let warm = warmth.near(pos, 4.5);
    let rain_factor = 1.0 - weather.blend * 0.3;

    stats.hunger = (stats.hunger - dt * (100.0 / 540.0) * activity).max(0.0);
    stats.thirst = (stats.thirst - dt * (100.0 / 420.0) * activity * rain_factor).max(0.0);
    if state.sprinting {
        stats.energy -= dt * (100.0 / 240.0);
    } else if moving {
        stats.energy -= dt * (100.0 / 600.0);
    } else {
        stats.energy += dt * (100.0 / 300.0);
    }
    if warm {
        stats.energy += dt * 6.0;
    }
    stats.energy = stats.energy.clamp(0.0, 100.0);

    if stats.hunger <= 0.0 {
        stats.health -= dt * 1.2;
    }
    if stats.thirst <= 0.0 {
        stats.health -= dt * 1.8;
    }
    if weather.blend > 0.5 && !warm {
        stats.health -= dt * 0.35;
        stats.energy -= dt * 1.5;
    }
    if stats.hunger > 45.0 && stats.thirst > 25.0 && stats.health > 0.0 {
        stats.health = (stats.health + dt * 0.6).min(100.0);
    }
    if stats.health <= 0.0 {
        stats.health = 0.0;
        ui_screen.mode = Mode::GameOver;
        ui_screen.panel = None;
        ui_screen.needs_rebuild = true;
        msg.say("คุณไม่รอดในป่า…");
    }
}

// ---------- Combat / harvesting ----------
fn front_dot(player_pos: Vec3, yaw: f32, target_pos: Vec3) -> (f32, f32) {
    let to = Vec2::new(target_pos.x - player_pos.x, target_pos.z - player_pos.z);
    let dist = to.length();
    if dist < 0.001 {
        return (0.0, 1.0);
    }
    let f = forward2(yaw);
    (to.normalize().dot(f), dist)
}

#[allow(clippy::too_many_arguments)]
pub fn combat_system(
    mut commands: Commands,
    assets: Res<SharedAssets>,
    screen: Res<GameScreen>,
    mut state: ResMut<PlayerState>,
    mut actions: ResMut<Actions>,
    mut inv: ResMut<Inventory>,
    mut equip: ResMut<Equipment>,
    mut msg: ResMut<Message>,
    mut colliders: ResMut<Colliders>,
    mut rng: ResMut<Rng>,
    mut queries: ParamSet<'_, '_, (Query<&Transform, With<PlayerMarker>>, Query<(Entity, &mut Transform, &mut Animal)>)>,
    mut trees_q: Query<(Entity, &mut TreePart)>,
    mut rocks_q: Query<(Entity, &mut RockPart)>,
) {
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    if !actions.take_attack() {
        return;
    }
    state.swing = 1.0;
    let ppos = match queries.p0().get_single() {
        Ok(tf) => tf.translation,
        Err(_) => return,
    };
    let yaw = state.yaw;
    let (damage, harvest_pow) = match equip.tool {
        Some(t) => (t.damage(), t.harvest()),
        None => (1.0, 1.0),
    };
    if let Some(tool) = equip.tool {
        equip.tool_dur -= 1.0;
        if equip.tool_dur <= 0.0 {
            msg.say(format!("{} พังแล้ว!", tool.name()));
            equip.tool = None;
            equip.tool_dur = 0.0;
        }
    }

    // 1) nearest animal (scan, then single hit)
    let mut target: Option<Entity> = None;
    let mut bd = 2.8f32;
    for (e, tf, animal) in queries.p1().iter() {
        if animal.dead {
            continue;
        }
        let (dot, dist) = front_dot(ppos, yaw, tf.translation);
        if dot > 0.25 && dist < bd {
            bd = dist;
            target = Some(e);
        }
    }
    if let Some(target_e) = target {
        let mut result: Option<(AnimalKind, bool, f32)> = None;
        for (e, mut tf, mut animal) in queries.p1().iter_mut() {
            if e != target_e {
                continue;
            }
            animal.hp -= damage;
            let f = forward2(yaw);
            tf.translation.x += f.x * 0.45;
            tf.translation.z += f.y * 0.45;
            tf.translation.y = terrain_height(tf.translation.x, tf.translation.z);
            let died = animal.hp <= 0.0;
            if died {
                animal.dead = true;
                animal.dead_t = 75.0;
            }
            result = Some((animal.kind, died, animal.hp.max(0.0)));
            break;
        }
        if let Some((kind, died, hp_left)) = result {
            if died {
                match kind {
                    AnimalKind::Deer => {
                        inv.add(ItemId::RawMeat, 2);
                        inv.add(ItemId::Hide, 1);
                        msg.say("ล่ากวางได้! เนื้อดิบ x2 หนังสัตว์ x1");
                    }
                    AnimalKind::Boar => {
                        inv.add(ItemId::RawMeat, 2);
                        inv.add(ItemId::Hide, 1);
                        msg.say("ล่าหมูป่าได้! เนื้อดิบ x2 หนังสัตว์ x1");
                    }
                    AnimalKind::Rabbit => {
                        inv.add(ItemId::RawMeat, 1);
                        inv.add(ItemId::Hide, 1);
                        msg.say("จับกระต่ายได้! เนื้อดิบ x1 หนังสัตว์ x1");
                    }
                    AnimalKind::Bird => {
                        inv.add(ItemId::RawMeat, 1);
                        msg.say("ยิงนกได้! เนื้อดิบ x1");
                    }
                }
            } else {
                msg.say(format!("โจมตี {} HP เหลือ {:.0}", kind.name(), hp_left));
            }
        }
        return;
    }

    // 2) Trees
    let mut best_tree: Option<(u32, f32, Vec3, f32, f32, usize)> = None;
    let mut bd = 3.2f32;
    for (_e, part) in &trees_q {
        let (dot, dist) = front_dot(ppos, yaw, part.base_pos);
        if dot > 0.2 && dist < bd {
            bd = dist;
            best_tree = Some((part.id, part.hp, part.base_pos, part.scale, part.yaw, part.collider));
        }
    }
    if let Some((id, hp, base_pos, scale, tyaw, collider_idx)) = best_tree {
        let new_hp = hp - harvest_pow;
        inv.add(ItemId::Wood, if equip.tool == Some(ToolKind::Axe) { 2 } else { 1 });
        if rng.next_f32() < 0.6 {
            inv.add(ItemId::Leaves, 1);
        }
        if new_hp <= 0.0 {
            let parts: Vec<Entity> = trees_q.iter().filter(|(_, p)| p.id == id).map(|(e, _)| e).collect();
            for e in parts {
                commands.entity(e).despawn();
            }
            if collider_idx < colliders.circles.len() {
                colliders.circles[collider_idx].r = 0.0;
            }
            let stump_e = crate::world::spawn_stump_mesh(&mut commands, &assets, StumpKind::Tree, base_pos, scale, tyaw);
            commands.entity(stump_e).insert(Stump {
                kind: StumpKind::Tree,
                timer: 90.0,
                pos: base_pos,
                scale,
                yaw: tyaw,
                radius: 0.45 * scale,
                collider: collider_idx,
            });
            msg.say("โค่นต้นไม้แล้ว! ได้ไม้ (ตอไม้จะงอกเป็นต้นใหม่)");
        } else {
            for (_e, mut p) in &mut trees_q {
                if p.id == id {
                    p.hp = new_hp;
                }
            }
            msg.say(format!("ตัดไม้! ได้ไม้+ใบไม้ (ต้นไม้ HP {:.0})", new_hp));
        }
        return;
    }

    // 3) Rocks
    let mut best_rock: Option<(u32, f32, Vec3, f32, f32, usize)> = None;
    let mut bd = 3.0f32;
    for (_e, part) in &rocks_q {
        let (dot, dist) = front_dot(ppos, yaw, part.base_pos);
        if dot > 0.2 && dist < bd {
            bd = dist;
            best_rock = Some((part.id, part.hp, part.base_pos, part.scale, part.yaw, part.collider));
        }
    }
    if let Some((id, hp, base_pos, scale, ryaw, collider_idx)) = best_rock {
        let new_hp = hp - harvest_pow;
        inv.add(ItemId::Stone, if equip.tool == Some(ToolKind::Knife) { 2 } else { 1 });
        if new_hp <= 0.0 {
            let parts: Vec<Entity> = rocks_q.iter().filter(|(_, p)| p.id == id).map(|(e, _)| e).collect();
            for e in parts {
                commands.entity(e).despawn();
            }
            if collider_idx < colliders.circles.len() {
                colliders.circles[collider_idx].r = 0.0;
            }
            let stump_e = crate::world::spawn_stump_mesh(&mut commands, &assets, StumpKind::Rock, base_pos, scale, ryaw);
            commands.entity(stump_e).insert(Stump {
                kind: StumpKind::Rock,
                timer: 120.0,
                pos: base_pos,
                scale,
                yaw: ryaw,
                radius: 0.95 * scale,
                collider: collider_idx,
            });
            msg.say("ทุบหินแตกแล้ว! ได้หิน");
        } else {
            for (_e, mut p) in &mut rocks_q {
                if p.id == id {
                    p.hp = new_hp;
                }
            }
            msg.say(format!("ขุดหิน! ได้หิน (ก้อนหิน HP {:.0})", new_hp));
        }
    }
}

// ---------- Interact ----------
fn consider_best(best: &mut Option<(f32, Cand)>, d: f32, c: Cand) {
    if best.as_ref().map(|(bd, _)| d < *bd).unwrap_or(true) {
        *best = Some((d, c));
    }
}

enum Cand {
    Bush(u32),
    Mushroom(u32, Vec3),
    Pond,
    Campfire,
}

#[allow(clippy::too_many_arguments)]
pub fn interact_system(
    mut commands: Commands,
    screen: Res<GameScreen>,
    mut actions: ResMut<Actions>,
    mut stats: ResMut<Stats>,
    mut inv: ResMut<Inventory>,
    mut msg: ResMut<Message>,
    mut bushes: Query<(&mut BushPlant, &Transform)>,
    mushrooms: Query<(Entity, &Transform, &Mushroom)>,
    player: Query<&Transform, With<PlayerMarker>>,
    warmth: Res<WarmthPoints>,
    mut mush_respawns: ResMut<MushroomRespawns>,
) {
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    if !actions.take_interact() {
        return;
    }
    let Ok(ptf) = player.get_single() else { return };
    let ppos = ptf.translation;

    let mut best: Option<(f32, Cand)> = None;
    let bush_data: Vec<(u32, bool, Vec3)> = bushes.iter().map(|(b, tf)| (b.id, b.timer <= 0.0, tf.translation)).collect();
    for (id, ready, pos) in bush_data {
        if !ready {
            continue;
        }
        let d = pos.distance(ppos);
        if d < 3.0 {
            consider_best(&mut best, d, Cand::Bush(id));
        }
    }
    for (_e, tf, m) in &mushrooms {
        let d = tf.translation.distance(ppos);
        if d < 2.4 {
            consider_best(&mut best, d, Cand::Mushroom(m.id, tf.translation));
        }
    }
    let pond = crate::world::pond_pos();
    let pd = Vec2::new(ppos.x - pond.x, ppos.z - pond.y).length();
    if pd < 7.2 {
        consider_best(&mut best, pd, Cand::Pond);
    }
    if let Some((d, _p)) = warmth.nearest(ppos) {
        if d < 4.0 {
            consider_best(&mut best, d, Cand::Campfire);
        }
    }

    match best {
        Some((_, Cand::Bush(id))) => {
            for (mut b, _tf) in &mut bushes {
                if b.id == id {
                    b.timer = b.total;
                }
            }
            inv.add(ItemId::Berries, 3);
            msg.say("เก็บบอร์รี่ x3 (พุ่มจะคืนผลใน 60 วิ)");
        }
        Some((_, Cand::Mushroom(id, pos))) => {
            let parts: Vec<Entity> = mushrooms.iter().filter(|(_, _, m)| m.id == id).map(|(e, _, _)| e).collect();
            for e in parts {
                commands.entity(e).despawn();
            }
            let ground = terrain_height(pos.x, pos.z);
            mush_respawns.queue.push((25.0, Vec3::new(pos.x, ground, pos.z)));
            inv.add(ItemId::Mushroom, 1);
            msg.say("เก็บเห็ด x1");
        }
        Some((_, Cand::Pond)) => {
            stats.thirst = (stats.thirst + 48.0).min(100.0);
            stats.energy = (stats.energy + 3.0).min(100.0);
            msg.say("ดื่มน้ำที่บ่อ น้ำ +48");
        }
        Some((_, Cand::Campfire)) => {
            if inv.count(ItemId::RawMeat) > 0 {
                inv.remove(ItemId::RawMeat, 1);
                inv.add(ItemId::CookedMeat, 1);
                msg.say("ปรุงเนื้อสุกที่กองไฟแล้ว");
            } else if stats.health < 90.0 {
                stats.health = (stats.health + 4.0).min(100.0);
                msg.say("ผิงไฟอุ่น ๆ เลือด +4");
            } else {
                msg.say("กองไฟอบอุ่น (มีเนื้อดิบแล้วปรุงสุกได้ที่นี่)");
            }
        }
        None => msg.say("ไม่มีอะไรให้เก็บ/ใช้ใกล้ตัว — ลองตัดไม้ ขุดหิน หรือเดินไปบ่อน้ำ"),
    }
}

// ---------- Tool view + torch ----------
pub fn tool_view_system(
    equip: Res<Equipment>,
    state: Res<PlayerState>,
    mut views: Query<(&ToolView, &mut Visibility, &mut Transform)>,
) {
    for (view, mut vis, mut tf) in &mut views {
        let show = equip.tool == Some(view.kind);
        *vis = if show { Visibility::Visible } else { Visibility::Hidden };
        let swing = state.swing;
        let pitch = -0.35 - swing * 1.3;
        tf.rotation = Quat::from_euler(EulerRot::XYZ, pitch, 0.25, -0.35 - swing * 0.4);
    }
}

pub fn torch_system(
    time: Res<Time>,
    equip: Res<Equipment>,
    player: Query<&Transform, With<PlayerMarker>>,
    mut lights: Query<(&mut PointLight, &mut Transform), (With<TorchLight>, Without<PlayerMarker>)>,
) {
    let Ok(ptf) = player.get_single() else { return };
    let t = time.elapsed_seconds();
    for (mut light, mut tf) in &mut lights {
        tf.translation = ptf.translation + Vec3::new(0.0, 1.7, 0.0);
        light.intensity = if equip.torch_on && equip.has_torch {
            60000.0 + (t * 13.0).sin() * 8000.0
        } else {
            0.0
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn craft_axe_deducts_and_equips() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Wood, 2);
        inv.add(ItemId::Stone, 2);
        let mut equip = Equipment::default();
        let mut msg = Message::default();
        assert!(craft(RecipeId::Axe, &mut inv, &mut equip, &mut msg));
        assert_eq!(inv.count(ItemId::Wood), 0);
        assert_eq!(equip.tool, Some(ToolKind::Axe));
        assert_eq!(equip.capacity(), 30.0);
    }

    #[test]
    fn craft_fails_without_materials() {
        let mut inv = Inventory::default();
        let mut equip = Equipment::default();
        let mut msg = Message::default();
        assert!(!craft(RecipeId::Spear, &mut inv, &mut equip, &mut msg));
        assert_eq!(equip.tool, None);
    }

    #[test]
    fn eat_best_prefers_cooked_and_tracks_nutrients() {
        let mut stats = Stats::default();
        stats.hunger = 10.0;
        let mut inv = Inventory::default();
        inv.add(ItemId::Berries, 1);
        inv.add(ItemId::CookedMeat, 1);
        let mut msg = Message::default();
        let mut rng = Rng(12345);
        eat_best(&mut stats, &mut inv, &mut msg, &mut rng);
        assert_eq!(inv.count(ItemId::CookedMeat), 0);
        assert_eq!(inv.count(ItemId::Berries), 1);
        assert_eq!(stats.hunger, 55.0);
        assert_eq!(stats.calories, 420.0);
        assert_eq!(stats.protein, 35.0);
    }

    #[test]
    fn weight_and_backpack_capacity() {
        let mut inv = Inventory::default();
        inv.add(ItemId::Stone, 10);
        assert_eq!(inv.weight(), 7.0);
        let mut equip = Equipment::default();
        inv.add(ItemId::Wood, 2);
        let mut msg = Message::default();
        inv.add(ItemId::Leaves, 4);
        assert!(craft(RecipeId::Backpack, &mut inv, &mut equip, &mut msg));
        assert_eq!(equip.capacity(), 50.0);
    }
}
