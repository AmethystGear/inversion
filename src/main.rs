use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::camera::RenderTarget;
use bevy::render::render_resource::*;
use bevy::render::view::RenderLayers;
use bevy::sprite::{Material2d, Material2dPlugin};

// --------- Invertible Material (Group 3) ----------
#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct InvertibleMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub world_texture: Handle<Image>,
}

impl Material2d for InvertibleMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/inverse_material.wgsl".into()
    }
}

// --------- Layers ----------
const LAYER_WORLD: usize = 1;

#[derive(Component)]
struct Mover;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(Material2dPlugin::<InvertibleMaterial>::default())
        .add_systems(Startup, setup)
        .add_systems(Update, animate)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_materials: ResMut<Assets<ColorMaterial>>,
    mut invertible_materials: ResMut<Assets<InvertibleMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // Create off-screen image for the world pass
    let size = Extent3d {
        width: 512,
        height: 512,
        ..default()
    };
    let mut image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
        },
        ..default()
    };
    image.resize(size);
    let world_image_handle = images.add(image);

    // Terrain camera (renders world to off-screen texture)
    commands.spawn((
        Camera2d,
        Camera {
            order: 0,
            target: RenderTarget::Image(world_image_handle.clone().into()),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1000.0), // camera z must be positive
        GlobalTransform::default(),
        RenderLayers::layer(LAYER_WORLD),
    ));

    // Main camera (renders to screen)
    commands.spawn((
        Camera2d,
        Camera::default(),
        Transform::from_xyz(0.0, 0.0, 1000.0),
        GlobalTransform::default(),
    ));

    // ---- Group 1: world geometry (white square) ----
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(300.0, 300.0))),
        MeshMaterial2d(color_materials.add(ColorMaterial::from(Color::WHITE))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        RenderLayers::layer(LAYER_WORLD),
    ));

    // ---- Group 2: non-invertible entity (red square) ----
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(80.0, 80.0))),
        MeshMaterial2d(color_materials.add(ColorMaterial::from(Color::srgb(1.0, 0.0, 0.0)))),
        Transform::from_xyz(-150.0, 150.0, 10.0),
    ));

    //---- Group 3: invertible entity (moving square) ----
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(80.0, 80.0))),
        MeshMaterial2d(invertible_materials.add(InvertibleMaterial {
            world_texture: world_image_handle,
        })),
        Transform::from_xyz(-250.0, 0.0, 10.0),
        Mover,
    ));
}

// Move the invertible square back and forth
fn animate(time: Res<Time>, mut q: Query<&mut Transform, With<Mover>>) {
    for mut transform in &mut q {
        transform.translation.x = (time.elapsed_secs().sin()) * 200.0;
    }
}
