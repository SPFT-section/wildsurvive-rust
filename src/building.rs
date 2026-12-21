use crate::player::{Inventory, ItemId, Message};
use crate::textures::SharedAssets;
use crate::ui::{GameScreen, Mode};
use crate::world::{terrain_height, BoxCol, Colliders, WarmthPoints};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BuildPiece {
    Foundation,
    Wall,
    Roof,
    Door,
    Fence,
    Campfire,
}
impl BuildPiece {
    pub fn name(&self) -> &'static str {
        match self {
            BuildPiece::Foundation => "ฐานพื้น",
            BuildPiece::Wall => "ผนังไม้",
            BuildPiece::Roof => "หลังคา",
            BuildPiece::Door => "ประตู",
            BuildPiece::Fence => "รั้ว",
            BuildPiece::Campfire => "กองไฟ",
        }
    }
    pub fn costs(&self) -> &'static [(ItemId, u32)] {
        match self {
            BuildPiece::Foundation => &[(ItemId::Wood, 4), (ItemId::Stone, 2)],
            BuildPiece::Wall => &[(ItemId::Wood, 3)],
            BuildPiece::Roof => &[(ItemId::Wood, 4), (ItemId::Leaves, 2)],
            BuildPiece::Door => &[(ItemId::Wood, 2)],
            BuildPiece::Fence => &[(ItemId::Wood, 2)],
            BuildPiece::Campfire => &[(ItemId::Wood, 3), (ItemId::Stone, 3)],
        }
    }
    pub const ALL: [BuildPiece; 6] = [
        BuildPiece::Foundation,
        BuildPiece::Wall,
        BuildPiece::Roof,
        BuildPiece::Door,
        BuildPiece::Fence,
        BuildPiece::Campfire,
    ];
}

#[derive(Component)]
pub struct Structure;
#[derive(Component)]
pub struct CampfireLight {
    pub phase: f32,
}

fn tf(pos: Vec3, yaw: f32, scale: Vec3) -> Transform {
    Transform::from_translation(pos)
        .with_rotation(Quat::from_rotation_y(yaw))
        .with_scale(scale)
}
fn rot_y(v: Vec3, yaw: f32) -> Vec3 {
    Quat::from_rotation_y(yaw) * v
}

#[allow(clippy::too_many_arguments)]
fn spawn_piece(
    commands: &mut Commands,
    _assets: &SharedAssets,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    t: Transform,
    structure: bool,
) -> Entity {
    let e = commands
        .spawn(PbrBundle {
            mesh,
            material: mat,
            transform: t,
            ..default()
        })
        .id();
    if structure {
        commands.entity(e).insert(Structure);
    }
    e
}

#[allow(clippy::too_many_arguments)]
pub fn place_piece(
    commands: &mut Commands,
    assets: &SharedAssets,
    piece: BuildPiece,
    player_pos: Vec3,
    yaw: f32,
    inv: &mut Inventory,
    colliders: &mut Colliders,
    warmth: &mut WarmthPoints,
    msg: &mut Message,
) -> bool {
    let costs = piece.costs();
    if !inv.can_afford(costs) {
        msg.say(format!("วาง {} ไม่ได้: ทรัพยากรไม่พอ", piece.name()));
        return false;
    }
    for (item, n) in costs {
        inv.remove(*item, *n);
    }
    let fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let raw = player_pos + fwd * 3.4;
    let gx = (raw.x / 3.0).round() * 3.0;
    let gz = (raw.z / 3.0).round() * 3.0;
    let ground = terrain_height(gx, gz);
    let base = Vec3::new(gx, ground, gz);
    let snap_yaw = (yaw / (std::f32::consts::FRAC_PI_2)).round() * std::f32::consts::FRAC_PI_2;

    let along_x = snap_yaw.cos().abs() > 0.5;
    let wall_box = |colliders: &mut Colliders, thickness: f32| {
        let half = if along_x {
            Vec2::new(1.5, thickness)
        } else {
            Vec2::new(thickness, 1.5)
        };
        colliders.boxes.push(BoxCol {
            min: Vec2::new(gx, gz) - half,
            max: Vec2::new(gx, gz) + half,
        });
    };

    match piece {
        BuildPiece::Foundation => {
            spawn_piece(
                commands,
                assets,
                assets.cuboid.clone(),
                assets.mats.wood.clone(),
                tf(base + Vec3::new(0.0, 0.15, 0.0), snap_yaw, Vec3::new(3.0, 0.3, 3.0)),
                true,
            );
        }
        BuildPiece::Wall => {
            spawn_piece(
                commands,
                assets,
                assets.cuboid.clone(),
                assets.mats.wood.clone(),
                tf(base + Vec3::new(0.0, 1.2, 0.0), snap_yaw, Vec3::new(3.0, 2.4, 0.2)),
                true,
            );
            wall_box(colliders, 0.12);
        }
        BuildPiece::Roof => {
            spawn_piece(
                commands,
                assets,
                assets.cone.clone(),
                assets.mats.wood.clone(),
                tf(base + Vec3::new(0.0, 3.1, 0.0), snap_yaw, Vec3::new(4.4, 1.6, 4.4)),
                true,
            );
        }
        BuildPiece::Door => {
            for sx in [-1.35f32, 1.35] {
                let off = rot_y(Vec3::new(sx, 1.2, 0.0), snap_yaw);
                spawn_piece(
                    commands,
                    assets,
                    assets.cuboid.clone(),
                    assets.mats.wood.clone(),
                    tf(base + off, snap_yaw, Vec3::new(0.28, 2.4, 0.28)),
                    true,
                );
            }
            let off = rot_y(Vec3::new(0.0, 2.3, 0.0), snap_yaw);
            spawn_piece(
                commands,
                assets,
                assets.cuboid.clone(),
                assets.mats.wood.clone(),
                tf(base + off, snap_yaw, Vec3::new(3.0, 0.3, 0.28)),
                true,
            );
        }
        BuildPiece::Fence => {
            spawn_piece(
                commands,
                assets,
                assets.cuboid.clone(),
                assets.mats.wood.clone(),
                tf(base + Vec3::new(0.0, 0.55, 0.0), snap_yaw, Vec3::new(3.0, 1.1, 0.14)),
                true,
            );
            wall_box(colliders, 0.1);
        }
        BuildPiece::Campfire => {
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU;
                let off = Vec3::new(a.cos() * 0.55, 0.12, a.sin() * 0.55);
                spawn_piece(
                    commands,
                    assets,
                    assets.sphere_low.clone(),
                    assets.mats.rock.clone(),
                    tf(base + off, a, Vec3::splat(0.34)),
                    true,
                );
            }
            for i in 0..3 {
                let t = Transform::from_translation(base + Vec3::new(0.0, 0.16, 0.0))
                    .with_rotation(Quat::from_euler(
                        EulerRot::YXZ,
                        std::f32::consts::FRAC_PI_2,
                        i as f32 * 2.1,
                        0.0,
                    ))
                    .with_scale(Vec3::new(0.14, 0.85, 0.14));
                spawn_piece(commands, assets, assets.cylinder.clone(), assets.mats.bark.clone(), t, true);
            }
            // orange core
            spawn_piece(
                commands,
                assets,
                assets.sphere.clone(),
                assets.mats.orange.clone(),
                tf(base + Vec3::new(0.0, 0.28, 0.0), 0.0, Vec3::new(0.4, 0.3, 0.4)),
                true,
            );
            commands.spawn((
                PointLight {
                    color: Color::srgba(1.0, 0.55, 0.22, 1.0),
                    intensity: 26000.0,
                    range: 10.0,
                    ..default()
                },
                Transform::from_translation(base + Vec3::new(0.0, 1.0, 0.0)),
                CampfireLight { phase: gx * 1.7 + gz },
            ));
            warmth.pts.push(base + Vec3::new(0.0, 0.5, 0.0));
        }
    }
    msg.say(format!("วาง {} แล้ว", piece.name()));
    true
}

pub fn flicker_campfires(time: Res<Time>, screen: Res<GameScreen>, mut lights: Query<(&mut PointLight, &CampfireLight)>) {
    if screen.mode != Mode::Playing {
        return;
    }
    let t = time.elapsed_seconds();
    for (mut light, marker) in &mut lights {
        light.intensity = 26000.0 + ((t * 11.0 + marker.phase).sin() + (t * 23.0 + marker.phase * 2.0).sin()) * 3500.0;
    }
}

pub fn clear_structures(
    commands: &mut Commands,
    structures: &Query<Entity, With<Structure>>,
    lights: &Query<Entity, With<CampfireLight>>,
    colliders: &mut Colliders,
    warmth: &mut WarmthPoints,
) {
    for e in structures.iter() {
        commands.entity(e).despawn();
    }
    for e in lights.iter() {
        commands.entity(e).despawn();
    }
    colliders.boxes.clear();
    warmth.pts.clear();
}
