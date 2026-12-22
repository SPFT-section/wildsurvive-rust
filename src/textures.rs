use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::mesh::MeshBuilder;
use bevy::render::texture::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};

const GROUND_PNG: &[u8] = include_bytes!("../assets/textures/ground.png");
const BARK_PNG: &[u8] = include_bytes!("../assets/textures/bark.png");
const LEAVES_PNG: &[u8] = include_bytes!("../assets/textures/leaves.png");
const ROCK_PNG: &[u8] = include_bytes!("../assets/textures/rock.png");
const WOOD_PNG: &[u8] = include_bytes!("../assets/textures/wood.png");

#[derive(Resource, Clone)]
pub struct Mats {
    pub ground: Handle<StandardMaterial>,
    pub bark: Handle<StandardMaterial>,
    pub leaves: Handle<StandardMaterial>,
    pub rock: Handle<StandardMaterial>,
    pub wood: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    pub berry: Handle<StandardMaterial>,
    pub deer: Handle<StandardMaterial>,
    pub boar: Handle<StandardMaterial>,
    pub rabbit: Handle<StandardMaterial>,
    pub bird: Handle<StandardMaterial>,
    pub white: Handle<StandardMaterial>,
    pub red: Handle<StandardMaterial>,
    pub orange: Handle<StandardMaterial>,
    pub steel: Handle<StandardMaterial>,
    pub dark: Handle<StandardMaterial>,
    pub leaf_plain: Handle<StandardMaterial>,
}

#[derive(Resource, Clone)]
pub struct SharedAssets {
    pub mats: Mats,
    pub sphere: Handle<Mesh>,
    pub sphere_low: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub cuboid: Handle<Mesh>,
}

fn add_tex(images: &mut Assets<Image>, bytes: &[u8]) -> Handle<Image> {
    let dyn_img = image::load_from_memory(bytes).expect("embedded png texture");
    let mut img = Image::from_dynamic(dyn_img, true, RenderAssetUsages::RENDER_WORLD);
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.address_mode_u = ImageAddressMode::Repeat;
    sampler.address_mode_v = ImageAddressMode::Repeat;
    sampler.address_mode_w = ImageAddressMode::Repeat;
    img.sampler = ImageSampler::Descriptor(sampler);
    images.add(img)
}

fn textured(mats: &mut Assets<StandardMaterial>, tex: Handle<Image>, color: Color) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: color,
        base_color_texture: Some(tex),
        perceptual_roughness: 0.9,
        ..default()
    })
}

fn plain(mats: &mut Assets<StandardMaterial>, color: Color, roughness: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: roughness,
        ..default()
    })
}

pub fn setup_textures(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let ground = textured(&mut materials, add_tex(&mut images, GROUND_PNG), Color::WHITE);
    let bark = textured(&mut materials, add_tex(&mut images, BARK_PNG), Color::WHITE);
    let leaves = textured(&mut materials, add_tex(&mut images, LEAVES_PNG), Color::WHITE);
    let rock = textured(&mut materials, add_tex(&mut images, ROCK_PNG), Color::WHITE);
    let wood = textured(&mut materials, add_tex(&mut images, WOOD_PNG), Color::WHITE);
    let water = materials.add(StandardMaterial {
        base_color: Color::srgba(0.12, 0.42, 0.78, 0.78),
        alpha_mode: bevy::render::alpha::AlphaMode::Blend,
        perceptual_roughness: 0.3,
        ..default()
    });
    let mats = Mats {
        ground,
        bark,
        leaves,
        rock,
        wood,
        water,
        berry: plain(&mut materials, Color::srgb(0.82, 0.14, 0.22), 0.5),
        deer: plain(&mut materials, Color::srgb(0.55, 0.42, 0.28), 0.95),
        boar: plain(&mut materials, Color::srgb(0.36, 0.28, 0.22), 0.95),
        rabbit: plain(&mut materials, Color::srgb(0.62, 0.60, 0.56), 0.95),
        bird: plain(&mut materials, Color::srgb(0.25, 0.38, 0.72), 0.8),
        white: plain(&mut materials, Color::srgb(0.93, 0.92, 0.88), 0.9),
        red: plain(&mut materials, Color::srgb(0.78, 0.18, 0.14), 0.8),
        orange: plain(&mut materials, Color::srgb(0.95, 0.55, 0.12), 0.7),
        steel: plain(&mut materials, Color::srgb(0.62, 0.65, 0.70), 0.35),
        dark: plain(&mut materials, Color::srgb(0.16, 0.13, 0.11), 0.9),
        leaf_plain: plain(&mut materials, Color::srgb(0.34, 0.62, 0.26), 0.95),
    };
    // Low-poly look: low segment counts + flat (faceted) normals on every primitive.
    fn flat(mut mesh: Mesh) -> Mesh {
        mesh.duplicate_vertices();
        mesh.compute_flat_normals();
        mesh
    }
    let mut cylinder_b = Cylinder::new(0.5, 1.0).mesh();
    cylinder_b.resolution = 8;
    let mut cone_b = Cone { radius: 0.5, height: 1.0 }.mesh();
    cone_b.resolution = 7;
    let assets = SharedAssets {
        mats,
        sphere: meshes.add(flat(Sphere::new(0.5).mesh().ico(2).unwrap())),
        sphere_low: meshes.add(flat(Sphere::new(0.5).mesh().ico(1).unwrap())),
        cylinder: meshes.add(flat(cylinder_b.build())),
        cone: meshes.add(flat(cone_b.build())),
        cuboid: meshes.add(Cuboid::new(1.0, 1.0, 1.0).mesh()),
    };
    commands.insert_resource(assets);
}
