use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::camera::RenderTarget;
use bevy::render::render_resource::*;
use bevy::render::view::RenderLayers;
use bevy::sprite::{Material2d, Material2dPlugin};
use bevy::window::WindowResized;

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct InvertibleMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub terrain_texture: Handle<Image>,
    #[uniform(2)]
    pub color_when_bg_white: Vec4,
    #[uniform(3)]
    pub color_when_bg_black: Vec4,
}

impl Material2d for InvertibleMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/inverse_material.wgsl".into()
    }
}

#[derive(Resource)]
struct TerrainImageHandle(pub Handle<Image>);

#[derive(Component)]
struct Mover;

#[derive(Component)]
struct Mover2;

#[derive(Component)]
struct OffscreenCamera;


fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(Material2dPlugin::<InvertibleMaterial>::default())
        .add_systems(Startup, setup)
        .add_systems(Update, (animate, animate2, resize_terrain_image))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_materials: ResMut<Assets<ColorMaterial>>,
    mut invertible_materials: ResMut<Assets<InvertibleMaterial>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let image = create_fullscreen_image(window);
    let terrain_image_handle = images.add(image);
    commands.insert_resource(TerrainImageHandle(terrain_image_handle.clone()));

    // Offscreen camera
    commands.spawn((
        Camera2d {
            ..default()
        },
        Camera {
            order: -1,
            target: RenderTarget::Image(terrain_image_handle.clone().into()),
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        Transform::from_xyz(0., 0.0, 1000.0),
        GlobalTransform::default(),
        RenderLayers::layer(2),
        OffscreenCamera
    ));

    // Main camera
    commands.spawn((
        Camera2d::default(),
        Transform::from_xyz(0., 0., 1000.0),
        GlobalTransform::default(),
        RenderLayers::layer(2).with(0)
    ));

    // Moving white square (renders to offscreen)
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(200., 200.))),
        MeshMaterial2d(color_materials.add(ColorMaterial::from(Color::WHITE))),
        Transform::from_xyz(0., 0., 0.),
        Mover2,
        RenderLayers::layer(2)
    ));

    // Invertible entity that reads the render texture
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(300., 300.))),
        MeshMaterial2d(invertible_materials.add(InvertibleMaterial {
            terrain_texture: terrain_image_handle.clone(),
            color_when_bg_white: Vec4::new(1., 0., 0., 1.),
            color_when_bg_black: Vec4::new(0., 0., 1., 1.),
        })),
        Transform::from_xyz(0., 0., 10.),
        Mover
    ));
}

fn animate(time: Res<Time>, mut q: Query<&mut Transform, With<Mover>>) {
    for mut transform in &mut q {
        transform.translation.x = (time.elapsed_secs().sin()) * 200.0;
        transform.translation.y = (time.elapsed_secs().cos()) * 200.0;
    }
}

fn animate2(time: Res<Time>, mut q: Query<&mut Transform, With<Mover2>>) {
    for mut transform in &mut q {
        transform.translation.x = (time.elapsed_secs().sin()) * 0.0;
        transform.translation.y = (time.elapsed_secs().cos()) * 100.0;
    }
}

fn resize_terrain_image(
    resize_events: EventReader<WindowResized>,
    mut images: ResMut<Assets<Image>>,
    mut invertible_materials: ResMut<Assets<InvertibleMaterial>>,
    mut terrain_handle_res: ResMut<TerrainImageHandle>,
    mut offscreen_camera: Query<&mut Camera, With<OffscreenCamera>>,
    windows: Query<&Window>,
) {
    if resize_events.is_empty() {
        return;
    }
    let image = create_fullscreen_image(windows.single().expect("there should be one window."));
    let image = images.add(image);

    let mut offscreen_camera = offscreen_camera.single_mut().expect("there should be one offscreen camera.");
    offscreen_camera.target = RenderTarget::Image(image.clone().into());
    for (_, mat) in invertible_materials.iter_mut() {
        mat.terrain_texture = image.clone();
    }

    terrain_handle_res.0 = image;
}

fn create_fullscreen_image(window: &Window) -> Image {
    let size = Extent3d {
        width: window.physical_width(),
        height: window.physical_height(),
        depth_or_array_layers: 1,
    };
    let mut image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::RENDER_ATTACHMENT
                | TextureUsages::COPY_SRC,
            mip_level_count: 1,
            sample_count: 1,
            view_formats: &[],
        },
        ..default()
    };
    image.resize(size);
    image
}
