use crate::player::{damage_player, Equipment, Message, PlayerMarker, Stats};
use crate::textures::SharedAssets;
use crate::ui::{GameScreen, Mode};
use crate::world::{pond_pos, terrain_height, Rng};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimalKind {
    Deer,
    Boar,
    Rabbit,
    Bird,
}
impl AnimalKind {
    pub fn name(&self) -> &'static str {
        match self {
            AnimalKind::Deer => "กวาง",
            AnimalKind::Boar => "หมูป่า",
            AnimalKind::Rabbit => "กระต่าย",
            AnimalKind::Bird => "นก",
        }
    }
    fn speed(&self) -> f32 {
        match self {
            AnimalKind::Deer => 2.6,
            AnimalKind::Boar => 2.2,
            AnimalKind::Rabbit => 3.4,
            AnimalKind::Bird => 5.0,
        }
    }
    fn flee_speed(&self) -> f32 {
        match self {
            AnimalKind::Deer => 5.6,
            AnimalKind::Boar => 5.2,
            AnimalKind::Rabbit => 6.8,
            AnimalKind::Bird => 6.5,
        }
    }
    fn hp(&self) -> f32 {
        match self {
            AnimalKind::Deer => 22.0,
            AnimalKind::Boar => 34.0,
            AnimalKind::Rabbit => 10.0,
            AnimalKind::Bird => 6.0,
        }
    }
}

#[derive(Component)]
pub struct Animal {
    pub kind: AnimalKind,
    pub hp: f32,
    pub max_hp: f32,
    pub home: Vec3,
    pub target: Vec3,
    pub timer: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub attack_cd: f32,
    pub seed: f32,
    pub circle_a: f32,
}

#[derive(Component)]
pub struct Wing {
    pub side: f32,
    pub seed: f32,
}

fn tf(pos: Vec3, yaw: f32, scale: Vec3) -> Transform {
    Transform::from_translation(pos)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(scale)
}

fn part(commands: &mut Commands, _assets: &SharedAssets, mesh: Handle<Mesh>, mat: Handle<StandardMaterial>, t: Transform) -> Entity {
    commands
        .spawn(PbrBundle {
            mesh,
            material: mat,
            transform: t,
            ..default()
        })
        .id()
}

#[allow(clippy::too_many_arguments)]
fn spawn_animal(commands: &mut Commands, assets: &SharedAssets, kind: AnimalKind, pos: Vec3, seed: f32) -> Entity {
    let root = commands
        .spawn((
            Animal {
                kind,
                hp: kind.hp(),
                max_hp: kind.hp(),
                home: pos,
                target: pos,
                timer: 0.0,
                dead: false,
                dead_t: 0.0,
                attack_cd: 0.0,
                seed,
                circle_a: seed * 6.28,
            },
            Transform::from_translation(pos),
            Visibility::Visible,
            GlobalTransform::default(),
        ))
        .id();
    let mut parts: Vec<Entity> = Vec::new();
    match kind {
        AnimalKind::Deer => {
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.deer.clone(), tf(Vec3::new(0.0, 1.05, 0.0), 0.0, Vec3::new(0.85, 0.95, 1.55))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.deer.clone(), tf(Vec3::new(0.0, 1.5, 0.95), 0.0, Vec3::new(0.52, 0.55, 0.62))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.white.clone(), tf(Vec3::new(0.0, 1.42, 1.32), 0.0, Vec3::new(0.24, 0.24, 0.3))));
            for sx in [-1.0, 1.0] {
                parts.push(part(commands, assets, assets.cone.clone(), assets.mats.deer.clone(), tf(Vec3::new(sx * 0.2, 1.92, 0.88), 0.0, Vec3::new(0.16, 0.55, 0.16))));
                for sz in [0.5, -0.5] {
                    parts.push(part(commands, assets, assets.cylinder.clone(), assets.mats.deer.clone(), tf(Vec3::new(sx * 0.3, 0.45, sz), 0.0, Vec3::new(0.15, 0.9, 0.15))));
                }
            }
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.deer.clone(), tf(Vec3::new(0.0, 1.15, -0.85), 0.0, Vec3::splat(0.22))));
        }
        AnimalKind::Boar => {
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.boar.clone(), tf(Vec3::new(0.0, 0.78, 0.0), 0.0, Vec3::new(0.95, 0.9, 1.45))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.boar.clone(), tf(Vec3::new(0.0, 0.82, 0.85), 0.0, Vec3::new(0.6, 0.55, 0.6))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.dark.clone(), tf(Vec3::new(0.0, 0.72, 1.2), 0.0, Vec3::new(0.42, 0.32, 0.3))));
            for sx in [-1.0, 1.0] {
                let tusk = part(commands, assets, assets.cone.clone(), assets.mats.white.clone(), Transform::from_xyz(sx * 0.2, 0.62, 1.28).with_rotation(Quat::from_euler(EulerRot::XYZ, 1.9, 0.0, sx * -0.3)).with_scale(Vec3::new(0.09, 0.32, 0.09)));
                parts.push(tusk);
                for sz in [0.45, -0.45] {
                    parts.push(part(commands, assets, assets.cylinder.clone(), assets.mats.boar.clone(), tf(Vec3::new(sx * 0.38, 0.32, sz), 0.0, Vec3::new(0.2, 0.65, 0.2))));
                }
            }
        }
        AnimalKind::Rabbit => {
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.rabbit.clone(), tf(Vec3::new(0.0, 0.42, 0.0), 0.0, Vec3::new(0.62, 0.58, 0.72))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.rabbit.clone(), tf(Vec3::new(0.0, 0.72, 0.45), 0.0, Vec3::new(0.42, 0.42, 0.45))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.white.clone(), tf(Vec3::new(0.0, 0.5, -0.42), 0.0, Vec3::splat(0.2))));
            for sx in [-1.0, 1.0] {
                parts.push(part(commands, assets, assets.cone.clone(), assets.mats.rabbit.clone(), Transform::from_xyz(sx * 0.13, 1.18, 0.42).with_rotation(Quat::from_euler(EulerRot::XYZ, -0.15, 0.0, sx * -0.15)).with_scale(Vec3::new(0.13, 0.75, 0.13))));
                parts.push(part(commands, assets, assets.cylinder.clone(), assets.mats.rabbit.clone(), tf(Vec3::new(sx * 0.22, 0.16, 0.32), 0.0, Vec3::new(0.13, 0.34, 0.13))));
            }
        }
        AnimalKind::Bird => {
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.bird.clone(), tf(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::new(0.42, 0.34, 0.75))));
            parts.push(part(commands, assets, assets.sphere.clone(), assets.mats.bird.clone(), tf(Vec3::new(0.0, 0.2, 0.42), 0.0, Vec3::splat(0.3))));
            parts.push(part(commands, assets, assets.cone.clone(), assets.mats.orange.clone(), Transform::from_xyz(0.0, 0.16, 0.68).with_rotation(Quat::from_euler(EulerRot::XYZ, std::f32::consts::FRAC_PI_2, 0.0, 0.0)).with_scale(Vec3::new(0.12, 0.3, 0.12))));
            for side in [-1.0f32, 1.0] {
                let w = commands
                    .spawn((
                        PbrBundle {
                            mesh: assets.cuboid.clone(),
                            material: assets.mats.bird.clone(),
                            transform: tf(Vec3::new(side * 0.75, 0.08, 0.0), 0.0, Vec3::new(1.25, 0.05, 0.5)),
                            ..default()
                        },
                        Wing { side, seed },
                    ))
                    .id();
                parts.push(w);
            }
        }
    }
    commands.entity(root).push_children(&parts);
    root
}

fn scatter(rng: &mut Rng, y_off: f32) -> Vec3 {
    loop {
        let a = rng.next_f32() * std::f32::consts::TAU;
        let r = rng.range(12.0, 46.0);
        let p = Vec2::new(a.cos() * r, a.sin() * r);
        if p.distance(pond_pos()) > 10.0 {
            return Vec3::new(p.x, terrain_height(p.x, p.y) + y_off, p.y);
        }
    }
}

pub fn setup_animals(mut commands: Commands, assets: Res<SharedAssets>, mut rng: ResMut<Rng>) {
    let plan: [(AnimalKind, usize, f32); 4] = [
        (AnimalKind::Deer, 5, 0.0),
        (AnimalKind::Boar, 3, 0.0),
        (AnimalKind::Rabbit, 6, 0.0),
        (AnimalKind::Bird, 4, 7.0),
    ];
    for (kind, count, y_off) in plan {
        for _ in 0..count {
            let pos = scatter(&mut rng, y_off);
            let seed = rng.next_f32() * 100.0;
            spawn_animal(&mut commands, &assets, kind, pos, seed);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_animals(
    time: Res<Time>,
    screen: Res<GameScreen>,
    mut rng: ResMut<Rng>,
    player: Query<&Transform, With<PlayerMarker>>,
    mut stats: ResMut<Stats>,
    equip: Res<Equipment>,
    mut msg: ResMut<Message>,
    mut animals: Query<(&mut Animal, &mut Transform), Without<PlayerMarker>>,
    mut wings: Query<(&Wing, &mut Transform), (Without<Animal>, Without<PlayerMarker>)>,
) {
    // Wing flap runs even on menu for a living backdrop, animal AI pauses off-game.
    let t = time.elapsed_seconds();
    for (wing, mut tf) in &mut wings {
        let flap = (t * 9.0 + wing.seed).sin() * 0.55;
        tf.rotation = Quat::from_euler(EulerRot::XYZ, 0.0, 0.0, flap * wing.side);
    }
    if screen.mode != Mode::Playing || screen.panel.is_some() {
        return;
    }
    let dt = time.delta_seconds().min(0.05);
    let ppos = player.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);

    for (mut a, mut tf) in &mut animals {
        if a.dead {
            tf.scale = Vec3::splat(0.001);
            a.dead_t -= dt;
            if a.dead_t <= 0.0 {
                let y_off = if a.kind == AnimalKind::Bird { 7.0 } else { 0.0 };
                let pos = scatter(&mut rng, y_off);
                a.home = pos;
                a.target = pos;
                a.hp = a.max_hp;
                a.dead = false;
                tf.translation = pos;
                tf.scale = Vec3::ONE;
            }
            continue;
        }
        tf.scale = Vec3::ONE;
        a.attack_cd = (a.attack_cd - dt).max(0.0);
        let to_player = Vec2::new(ppos.x - tf.translation.x, ppos.z - tf.translation.z);
        let dist_player = to_player.length();

        if a.kind == AnimalKind::Bird {
            a.circle_a += dt * 0.35;
            let center = a.home;
            let nx = center.x + a.circle_a.cos() * 13.0;
            let nz = center.z + a.circle_a.sin() * 13.0;
            let ny = terrain_height(nx, nz) + 7.0 + (t * 1.3 + a.seed).sin() * 1.2;
            let next = Vec3::new(nx, ny, nz);
            let dir = next - tf.translation;
            if dir.length() > 0.01 {
                let yaw = dir.x.atan2(dir.z);
                tf.rotation = Quat::from_rotation_y(yaw);
            }
            tf.translation = next;
            continue;
        }

        a.timer -= dt;
        let flee_range = match a.kind {
            AnimalKind::Deer => 7.0,
            AnimalKind::Rabbit => 5.0,
            AnimalKind::Boar => 0.0,
            AnimalKind::Bird => 0.0,
        };
        let enraged_boar = a.kind == AnimalKind::Boar && (a.hp < a.max_hp || dist_player < 2.6);

        let mut fleeing = false;
        if flee_range > 0.0 && dist_player < flee_range && dist_player > 0.01 {
            let away = -to_player.normalize();
            a.target = tf.translation + Vec3::new(away.x, 0.0, away.y) * 8.0;
            fleeing = true;
        } else if enraged_boar && dist_player > 0.01 {
            a.target = ppos;
        } else if a.timer <= 0.0 {
            a.timer = rng.range(2.5, 5.5);
            let off = rng.disc(10.0);
            let tx = (a.home.x + off.x).clamp(-50.0, 50.0);
            let tz = (a.home.z + off.y).clamp(-50.0, 50.0);
            a.target = Vec3::new(tx, 0.0, tz);
        }

        let to_t = Vec2::new(a.target.x - tf.translation.x, a.target.z - tf.translation.z);
        let d = to_t.length();
        if d > 0.4 {
            let speed = if fleeing {
                a.kind.flee_speed()
            } else if enraged_boar {
                a.kind.flee_speed()
            } else {
                a.kind.speed()
            };
            let step = (speed * dt).min(d);
            let dir = to_t / d;
            tf.translation.x += dir.x * step;
            tf.translation.z += dir.y * step;
            let yaw = dir.x.atan2(dir.y);
            tf.rotation = Quat::from_rotation_y(yaw);
        }
        let flat_len = Vec2::new(tf.translation.x, tf.translation.z).length();
        if flat_len > 52.0 {
            let s = 52.0 / flat_len;
            tf.translation.x *= s;
            tf.translation.z *= s;
            a.home = tf.translation;
            a.target = tf.translation;
        }
        tf.translation.y = terrain_height(tf.translation.x, tf.translation.z);

        if enraged_boar && dist_player < 1.4 && a.attack_cd <= 0.0 {
            a.attack_cd = 1.2;
            damage_player(&mut stats, &equip, 9.0, &mut msg, "หมูป่าชนคุณ! เลือดลด (เกราะหนังช่วยลด)");
        }
    }
}
