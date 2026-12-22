use crate::player::Message;
use crate::textures::SharedAssets;
use crate::ui::{GameScreen, Mode};
use bevy::prelude::*;
use bevy::render::mesh::{MeshBuilder, VertexAttributeValues};
use std::collections::HashMap;

#[derive(Resource)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let v = x.wrapping_mul(0x2545F4914F6CDD1D);
        ((v >> 40) as f32) / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next_f32()
    }
    pub fn disc(&mut self, radius: f32) -> Vec2 {
        let a = self.next_f32() * std::f32::consts::TAU;
        let r = radius * self.next_f32().sqrt();
        Vec2::new(a.cos() * r, a.sin() * r)
    }
}

pub fn pond_pos() -> Vec2 {
    Vec2::new(18.0, -14.0)
}
pub fn water_y() -> f32 {
    -0.55
}

pub fn terrain_height(x: f32, z: f32) -> f32 {
    let d = (x * x + z * z).sqrt();
    let flat = (d / 14.0).clamp(0.0, 1.0);
    let flat = flat * flat * (3.0 - 2.0 * flat);
    let mut h = (x * 0.045).sin() * (z * 0.037).cos() * 2.6
        + ((x + z) * 0.013).sin() * 3.2
        + (x * 0.11).sin() * (z * 0.09).sin() * 0.7;
    h *= flat;
    let p = pond_pos();
    let pd = ((x - p.x) * (x - p.x) + (z - p.y) * (z - p.y)).sqrt();
    let pw = 1.0 - (pd / 10.0).clamp(0.0, 1.0);
    let pw = pw * pw * (3.0 - 2.0 * pw);
    h = h * (1.0 - pw) + (-1.35) * pw;
    h
}

#[derive(Clone)]
pub struct CircleCol {
    pub pos: Vec2,
    pub r: f32,
}
#[derive(Clone)]
pub struct BoxCol {
    pub min: Vec2,
    pub max: Vec2,
}
#[derive(Resource, Default)]
pub struct Colliders {
    pub circles: Vec<CircleCol>,
    pub boxes: Vec<BoxCol>,
}

#[derive(Resource, Default)]
pub struct WarmthPoints {
    pub pts: Vec<Vec3>,
}
impl WarmthPoints {
    pub fn near(&self, pos: Vec3, radius: f32) -> bool {
        self.pts.iter().any(|p| p.distance(pos) <= radius)
    }
    pub fn nearest(&self, pos: Vec3) -> Option<(f32, Vec3)> {
        self.pts
            .iter()
            .map(|p| (p.distance(pos), *p))
            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
    }
}

#[derive(Resource, Default)]
pub struct MushroomRespawns {
    pub queue: Vec<(f32, Vec3)>,
}

#[derive(Resource)]
pub struct DayCycle {
    pub t: f32, // 0 = sunrise, 0.25 = noon, 0.5 = sunset, 0.75 = midnight
    pub day: u32,
}
impl Default for DayCycle {
    fn default() -> Self {
        Self { t: 0.07, day: 1 }
    }
}
impl DayCycle {
    pub fn day_factor(&self) -> f32 {
        (self.t * std::f32::consts::TAU).sin().clamp(0.0, 1.0)
    }
    pub fn is_day(&self) -> bool {
        (self.t * std::f32::consts::TAU).sin() > 0.0
    }
}

#[derive(Resource)]
pub struct Weather {
    pub raining: bool,
    pub blend: f32, // 0 clear .. 1 raining (smoothed)
    pub timer: f32,
}
impl Default for Weather {
    fn default() -> Self {
        Self { raining: false, blend: 0.0, timer: 55.0 }
    }
}

#[derive(Component)]
pub struct TreePart {
    pub id: u32,
    pub hp: f32,
    pub base_pos: Vec3,
    pub scale: f32,
    pub yaw: f32,
    pub collider: usize,
}
#[derive(Component)]
pub struct RockPart {
    pub id: u32,
    pub hp: f32,
    pub base_pos: Vec3,
    pub scale: f32,
    pub yaw: f32,
    pub collider: usize,
}
#[derive(Component)]
pub struct BushPlant {
    pub id: u32,
    pub timer: f32,
    pub total: f32,
    pub pos: Vec3,
}
#[derive(Component)]
pub struct Berry {
    pub bush: u32,
}
#[derive(Component)]
pub struct Mushroom {
    pub id: u32,
}
#[derive(Clone, Copy, PartialEq)]
pub enum StumpKind {
    Tree,
    Rock,
}
#[derive(Component)]
pub struct Stump {
    pub kind: StumpKind,
    pub timer: f32,
    pub pos: Vec3,
    pub scale: f32,
    pub yaw: f32,
    pub radius: f32,
    pub collider: usize,
}
#[derive(Component)]
pub struct SunLight;

fn tf(pos: Vec3, yaw: f32, scale: Vec3) -> Transform {
    Transform::from_translation(pos)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(scale)
}

pub fn spawn_tree_parts(
    commands: &mut Commands,
    assets: &SharedAssets,
    id: u32,
    hp: f32,
    collider: usize,
    base: Vec3,
    s: f32,
    yaw: f32,
) {
    let mk = |commands: &mut Commands, mesh: Handle<Mesh>, mat: Handle<StandardMaterial>, t: Transform| {
        commands.spawn((
            PbrBundle {
                mesh,
                material: mat,
                transform: t,
                ..default()
            },
            TreePart {
                id,
                hp,
                base_pos: base,
                scale: s,
                yaw,
                collider,
            },
        ));
    };
    mk(
        commands,
        assets.cylinder.clone(),
        assets.mats.bark.clone(),
        tf(base + Vec3::new(0.0, 1.3 * s, 0.0), yaw, Vec3::new(0.38 * s, 2.6 * s, 0.38 * s)),
    );
    mk(
        commands,
        assets.cone.clone(),
        assets.mats.leaves.clone(),
        tf(base + Vec3::new(0.0, 3.5 * s, 0.0), yaw, Vec3::new(3.1 * s, 2.7 * s, 3.1 * s)),
    );
    mk(
        commands,
        assets.cone.clone(),
        assets.mats.leaves.clone(),
        tf(base + Vec3::new(0.0, 4.9 * s, 0.0), yaw + 0.6, Vec3::new(2.1 * s, 2.0 * s, 2.1 * s)),
    );
    mk(
        commands,
        assets.sphere.clone(),
        assets.mats.leaf_plain.clone(),
        tf(base + Vec3::new(0.0, 5.9 * s, 0.0), yaw, Vec3::new(1.1 * s, 1.1 * s, 1.1 * s)),
    );
}

pub fn spawn_rock_parts(
    commands: &mut Commands,
    assets: &SharedAssets,
    id: u32,
    hp: f32,
    collider: usize,
    base: Vec3,
    s: f32,
    yaw: f32,
) {
    commands.spawn((
        PbrBundle {
            mesh: assets.sphere_low.clone(),
            material: assets.mats.rock.clone(),
            transform: tf(
                base + Vec3::new(0.0, 0.45 * s, 0.0),
                yaw,
                Vec3::new(1.9 * s, 1.15 * s, 1.5 * s),
            ),
            ..default()
        },
        RockPart {
            id,
            hp,
            base_pos: base,
            scale: s,
            yaw,
            collider,
        },
    ));
}

pub fn spawn_mushroom_pair(commands: &mut Commands, assets: &SharedAssets, id: u32, pos: Vec3) {
    commands.spawn((
        PbrBundle {
            mesh: assets.cylinder.clone(),
            material: assets.mats.white.clone(),
            transform: tf(pos + Vec3::new(0.0, 0.16, 0.0), 0.0, Vec3::new(0.13, 0.32, 0.13)),
            ..default()
        },
        Mushroom { id },
    ));
    commands.spawn((
        PbrBundle {
            mesh: assets.sphere.clone(),
            material: assets.mats.red.clone(),
            transform: tf(pos + Vec3::new(0.0, 0.36, 0.0), 0.0, Vec3::new(0.55, 0.28, 0.55)),
            ..default()
        },
        Mushroom { id },
    ));
}

pub fn spawn_stump_mesh(commands: &mut Commands, assets: &SharedAssets, kind: StumpKind, pos: Vec3, s: f32, yaw: f32) -> Entity {
    let (mesh, mat, scale, dy) = match kind {
        StumpKind::Tree => (
            assets.cylinder.clone(),
            assets.mats.bark.clone(),
            Vec3::new(0.42 * s, 0.5 * s, 0.42 * s),
            0.25 * s,
        ),
        StumpKind::Rock => (
            assets.sphere_low.clone(),
            assets.mats.rock.clone(),
            Vec3::new(1.1 * s, 0.55 * s, 0.9 * s),
            0.2 * s,
        ),
    };
    commands
        .spawn(PbrBundle {
            mesh,
            material: mat,
            transform: tf(pos + Vec3::new(0.0, dy, 0.0), yaw, scale),
            ..default()
        })
        .id()
}

fn scatter_pos(rng: &mut Rng, min_dist: f32) -> Vec2 {
    loop {
        let a = rng.next_f32() * std::f32::consts::TAU;
        let r = rng.range(min_dist, 50.0);
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        let pond = pond_pos();
        if p.distance(pond) > 9.0 {
            return p;
        }
    }
}

pub fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    assets: Res<SharedAssets>,
    mut colliders: ResMut<Colliders>,
    mut rng: ResMut<Rng>,
) {
    // Terrain (smooth heightfield)
    let mut terrain = Plane3d::default().mesh().size(120.0, 120.0).subdivisions(96).build();
    if let Some(positions) = terrain.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        if let VertexAttributeValues::Float32x3(vals) = positions {
            for p in vals.iter_mut() {
                let y = terrain_height(p[0], p[2]);
                p[1] = y;
            }
        }
    }
    if let Some(uvs) = terrain.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        if let VertexAttributeValues::Float32x2(vals) = uvs {
            for uv in vals.iter_mut() {
                uv[0] *= 28.0;
                uv[1] *= 28.0;
            }
        }
    }
    // Low-poly faceted terrain to match the flat-shaded props.
    terrain.duplicate_vertices();
    terrain.compute_flat_normals();
    commands.spawn(PbrBundle {
        mesh: meshes.add(terrain),
        material: assets.mats.ground.clone(),
        ..default()
    });

    // Pond
    let pond = pond_pos();
    commands.spawn(PbrBundle {
        mesh: assets.cylinder.clone(),
        material: assets.mats.water.clone(),
        transform: tf(
            Vec3::new(pond.x, water_y(), pond.y),
            0.0,
            Vec3::new(13.0, 0.08, 13.0),
        ),
        ..default()
    });

    // Sun
    let shadows = cfg!(not(target_os = "android"));
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadows_enabled: shadows,
            ..default()
        },
        Transform::from_xyz(30.0, 40.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunLight,
    ));

    // Trees
    for i in 0..46u32 {
        let p = scatter_pos(&mut rng, 7.0);
        let y = terrain_height(p.x, p.y);
        let base = Vec3::new(p.x, y, p.y);
        let s = rng.range(0.85, 1.3);
        let yaw = rng.next_f32() * std::f32::consts::TAU;
        let idx = colliders.circles.len();
        colliders.circles.push(CircleCol {
            pos: p,
            r: 0.45 * s,
        });
        spawn_tree_parts(&mut commands, &assets, i, 12.0, idx, base, s, yaw);
    }
    // Rocks
    for i in 0..28u32 {
        let p = scatter_pos(&mut rng, 6.0);
        let y = terrain_height(p.x, p.y);
        let base = Vec3::new(p.x, y, p.y);
        let s = rng.range(0.7, 1.5);
        let yaw = rng.next_f32() * std::f32::consts::TAU;
        let idx = colliders.circles.len();
        colliders.circles.push(CircleCol {
            pos: p,
            r: 0.95 * s,
        });
        spawn_rock_parts(&mut commands, &assets, 1000 + i, 10.0, idx, base, s, yaw);
    }
    // Berry bushes
    for i in 0..18u32 {
        let p = scatter_pos(&mut rng, 5.0);
        let y = terrain_height(p.x, p.y);
        let base = Vec3::new(p.x, y, p.y);
        commands.spawn((
            PbrBundle {
                mesh: assets.sphere.clone(),
                material: assets.mats.leaves.clone(),
                transform: tf(base + Vec3::new(0.0, 0.55, 0.0), rng.next_f32() * 3.0, Vec3::new(1.7, 1.05, 1.7)),
                ..default()
            },
            BushPlant {
                id: i,
                timer: 0.0,
                total: 60.0,
                pos: base,
            },
        ));
        for b in 0..4 {
            let a = b as f32 * 1.7 + rng.next_f32();
            let off = Vec3::new(a.cos() * 0.72, 0.85, a.sin() * 0.72);
            commands.spawn((
                PbrBundle {
                    mesh: assets.sphere.clone(),
                    material: assets.mats.berry.clone(),
                    transform: tf(base + off, 0.0, Vec3::splat(0.17)),
                    ..default()
                },
                Berry { bush: i },
            ));
        }
    }
    // Mushrooms
    for i in 0..14u32 {
        let p = scatter_pos(&mut rng, 4.0);
        let y = terrain_height(p.x, p.y);
        spawn_mushroom_pair(&mut commands, &assets, 2000 + i, Vec3::new(p.x, y, p.y));
    }
    // Grass tufts (decorative)
    for _ in 0..140 {
        let p = scatter_pos(&mut rng, 2.0);
        let y = terrain_height(p.x, p.y);
        let s = rng.range(0.5, 1.1);
        commands.spawn(PbrBundle {
            mesh: assets.cone.clone(),
            material: assets.mats.leaf_plain.clone(),
            transform: tf(
                Vec3::new(p.x, y + 0.35 * s, p.y),
                rng.next_f32() * std::f32::consts::TAU,
                Vec3::new(0.4 * s, 0.8 * s, 0.4 * s),
            ),
            ..default()
        });
    }
}

pub fn regrow_system(
    mut commands: Commands,
    assets: Res<SharedAssets>,
    mut colliders: ResMut<Colliders>,
    time: Res<Time>,
    screen: Res<GameScreen>,
    mut stumps: Query<(Entity, &mut Stump)>,
    mut mush_respawns: ResMut<MushroomRespawns>,
) {
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    let mut to_regrow: Vec<(Entity, StumpKind, Vec3, f32, f32, f32, usize)> = Vec::new();
    for (e, mut st) in &mut stumps {
        st.timer -= dt;
        if st.timer <= 0.0 {
            to_regrow.push((e, st.kind, st.pos, st.scale, st.yaw, st.radius, st.collider));
        }
    }
    for (e, kind, pos, s, yaw, radius, idx) in to_regrow {
        commands.entity(e).despawn();
        if idx < colliders.circles.len() {
            colliders.circles[idx].r = radius;
        }
        match kind {
            StumpKind::Tree => spawn_tree_parts(&mut commands, &assets, 5000 + idx as u32, 12.0, idx, pos, s, yaw),
            StumpKind::Rock => spawn_rock_parts(&mut commands, &assets, 6000 + idx as u32, 10.0, idx, pos, s, yaw),
        }
    }
    let mut ready: Vec<Vec3> = Vec::new();
    mush_respawns.queue.retain_mut(|(t, pos)| {
        *t -= dt;
        if *t <= 0.0 {
            ready.push(*pos);
            false
        } else {
            true
        }
    });
    for pos in ready {
        let id = 9000 + (pos.x * 100.0) as u32;
        spawn_mushroom_pair(&mut commands, &assets, id, pos);
    }
}

pub fn bush_system(
    time: Res<Time>,
    screen: Res<GameScreen>,
    mut bushes: Query<&mut BushPlant>,
    mut berries: Query<(&Berry, &mut Transform)>,
) {
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    let mut ready: HashMap<u32, bool> = HashMap::new();
    for mut b in &mut bushes {
        if b.timer > 0.0 {
            b.timer = (b.timer - dt).max(0.0);
        }
        ready.insert(b.id, b.timer <= 0.0);
    }
    for (berry, mut tf) in &mut berries {
        let r = ready.get(&berry.bush).copied().unwrap_or(false);
        tf.scale = Vec3::splat(if r { 0.17 } else { 0.01 });
    }
}

fn sky_color(day_factor: f32, rain_blend: f32) -> Color {
    let night = (0.04, 0.06, 0.11);
    let day = (0.52, 0.72, 0.90);
    let mut c = (
        night.0 + (day.0 - night.0) * day_factor,
        night.1 + (day.1 - night.1) * day_factor,
        night.2 + (day.2 - night.2) * day_factor,
    );
    let gray = (0.42, 0.47, 0.52);
    let k = rain_blend * 0.65;
    c.0 += (gray.0 - c.0) * k;
    c.1 += (gray.1 - c.1) * k;
    c.2 += (gray.2 - c.2) * k;
    Color::srgb(c.0, c.1, c.2)
}

#[allow(clippy::too_many_arguments)]
pub fn update_environment(
    time: Res<Time>,
    screen: Res<GameScreen>,
    mut day: ResMut<DayCycle>,
    mut weather: ResMut<Weather>,
    mut rng: ResMut<Rng>,
    mut sun: Query<(&mut Transform, &mut DirectionalLight), With<SunLight>>,
    mut fog: Query<&mut bevy::pbr::FogSettings>,
    mut ambient: ResMut<AmbientLight>,
    mut clear: ResMut<ClearColor>,
    mut msg: ResMut<Message>,
) {
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    day.t += dt / 300.0;
    if day.t >= 1.0 {
        day.t -= 1.0;
        day.day += 1;
        msg.say(format!("รอดมาได้อีกวัน! วันที่ {}", day.day));
    }
    weather.timer -= dt;
    if weather.timer <= 0.0 {
        weather.raining = !weather.raining;
        weather.timer = rng.range(45.0, 90.0);
    }
    let target = if weather.raining { 1.0 } else { 0.0 };
    weather.blend += (target - weather.blend) * (dt * 0.8).min(1.0);

    let a = day.t * std::f32::consts::TAU;
    let elev = a.sin();
    let dayf = elev.clamp(0.0, 1.0);
    let rain_k = 1.0 - weather.blend * 0.65;
    for (mut tf, mut light) in &mut sun {
        let pos = Vec3::new(a.cos() * 80.0, elev.max(-0.4) * 80.0 + 8.0, 30.0);
        *tf = Transform::from_translation(pos).looking_at(Vec3::ZERO, Vec3::Y);
        light.illuminance = 120.0 + 9000.0 * dayf * rain_k;
        let warm = (1.0 - (elev * 3.0).clamp(0.0, 1.0)).max(0.0);
        light.color = Color::srgb(1.0, 1.0 - warm * 0.35, 1.0 - warm * 0.6);
    }
    ambient.brightness = 0.16 + 0.45 * dayf * rain_k;
    let sky = sky_color(dayf, weather.blend);
    clear.0 = sky;
    for mut f in &mut fog {
        f.color = sky;
        f.falloff = bevy::pbr::FogFalloff::Linear {
            start: 30.0 - weather.blend * 14.0,
            end: 115.0 - weather.blend * 45.0,
        };
    }
}
