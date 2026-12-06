use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::Hdr,
    pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    post_process::bloom::Bloom,
    prelude::*,
};
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.035, 0.055)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.72, 0.80, 1.0),
            brightness: 420.0,
            ..default()
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Obamasam199Engine Engine".to_string(),
                resolution: (1600, 960).into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .init_resource::<EditorUi>()
        .init_resource::<VisualSettings>()
        .add_systems(Startup, setup_world)
        .add_systems(
            Update,
            (
                apply_camera_effects,
                apply_surface_presets,
                animate_water,
                animate_npcs,
                editor_camera_navigation,
                apply_lighting_settings,
            ),
        )
        .add_systems(EguiPrimaryContextPass, editor_ui)
        .run();
}

#[derive(Resource)]
struct EditorUi {
    view: AppView,
    tab: InspectorTab,
    project_name: String,
    project_path: Option<PathBuf>,
    status: String,
}

impl Default for EditorUi {
    fn default() -> Self {
        Self {
            view: AppView::Home,
            tab: InspectorTab::Scene,
            project_name: "Untitled World".to_string(),
            project_path: None,
            status: "Ready".to_string(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum AppView {
    Home,
    Editor,
}

#[derive(Clone, Copy, PartialEq)]
enum InspectorTab {
    Scene,
    Terrain,
    Water,
    Materials,
    Characters,
    Graphics,
}

#[derive(
    Resource, Serialize, Deserialize, Clone, Copy, PartialEq, Debug,
)]
enum QualityPreset {
    Performance,
    Balanced,
    Cinematic,
    Stylized,
    Custom,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
enum TerrainPreset {
    Alpine,
    Tropical,
    Desert,
    Stylized,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
enum WaterPreset {
    Ocean,
    Lake,
    Pool,
    Tropical,
    Lava,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
enum MaterialPreset {
    Natural,
    Stylized,
    Clay,
}

#[derive(Resource, Serialize, Deserialize, Clone, Copy)]
#[serde(default)]
struct VisualSettings {
    quality: QualityPreset,
    terrain: TerrainPreset,
    water: WaterPreset,
    material: MaterialPreset,
    ssao: bool,
    taa: bool,
    fog: bool,
    npc_count: u8,
    terrain_detail: u8,
    ssao_quality: u8,
    sun_intensity: f32,
    water_wave_strength: f32,
}

impl Default for VisualSettings {
    fn default() -> Self {
        Self {
            quality: QualityPreset::Balanced,
            terrain: TerrainPreset::Alpine,
            water: WaterPreset::Lake,
            material: MaterialPreset::Natural,
            ssao: true,
            taa: true,
            fog: true,
            npc_count: 8,
            terrain_detail: 64,
            ssao_quality: 2,
            sun_intensity: 1.0,
            water_wave_strength: 1.0,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct ForgeProject {
    format_version: u32,
    name: String,
    settings: VisualSettings,
}

#[derive(Component)]
struct EditorCamera;

#[derive(Component)]
struct EditorSun;

#[derive(Component)]
struct TerrainSurface;

#[derive(Component)]
struct WaterSurface;

#[derive(Component)]
struct NpcMotion {
    home: Vec3,
    phase: f32,
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Main scene camera. SSAO and temporal AA are real Bevy render components.
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(29.0, 22.0, 34.0)
            .looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
        Hdr,
        Msaa::Off,
        ScreenSpaceAmbientOcclusion::default(),
        TemporalAntiAliasing::default(),
        Bloom::NATURAL,
        EditorCamera,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: light_consts::lux::FULL_DAYLIGHT,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::YXZ,
            -0.65,
            -0.9,
            0.0,
        )),
        EditorSun,
    ));

    // A neutral studio floor keeps the editor readable in every environment preset.
    let ground = materials.add(StandardMaterial {
        base_color: Color::srgb(0.105, 0.125, 0.15),
        perceptual_roughness: 0.95,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(150.0, 150.0).build())),
        MeshMaterial3d(ground),
        Transform::from_xyz(0.0, -0.12, 0.0),
    ));

    // Procedural starter terrain, made from a broad base and sculpted hill forms.
    let terrain_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.34, 0.22),
        perceptual_roughness: 0.94,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(66.0, 66.0).build())),
        MeshMaterial3d(terrain_material),
        Transform::from_xyz(0.0, 0.015, 0.0),
        TerrainSurface,
    ));

    let hill_mesh = meshes.add(Sphere::new(1.0).mesh().uv(40, 24));
    let hill_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.31, 0.20),
        perceptual_roughness: 1.0,
        ..default()
    });
    for (position, scale) in [
        (Vec3::new(-17.0, 1.5, -15.0), Vec3::new(12.0, 4.4, 10.0)),
        (Vec3::new(-25.0, 2.2, 5.0), Vec3::new(9.0, 6.2, 12.0)),
        (Vec3::new(19.0, 1.3, -20.0), Vec3::new(13.0, 3.4, 9.0)),
        (Vec3::new(24.0, 2.0, 10.0), Vec3::new(10.0, 5.0, 13.0)),
    ] {
        commands.spawn((
            Mesh3d(hill_mesh.clone()),
            MeshMaterial3d(hill_material.clone()),
            Transform::from_translation(position).with_scale(scale),
            TerrainSurface,
        ));
    }

    let water_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.06, 0.30, 0.43, 0.82),
        alpha_mode: AlphaMode::Blend,
        metallic: 0.28,
        perceptual_roughness: 0.12,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(33.0, 24.0).build())),
        MeshMaterial3d(water_material),
        Transform::from_xyz(1.5, 0.24, 2.0),
        WaterSurface,
    ));

    spawn_city(&mut commands, &mut meshes, &mut materials, 1);
    spawn_trees(&mut commands, &mut meshes, &mut materials);
    spawn_npcs(&mut commands, &mut meshes, &mut materials, 8);
}

fn spawn_city(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    seed: u32,
) {
    let building_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let roof_mesh = meshes.add(Cuboid::new(1.04, 0.12, 1.04));

    for x in -2_i32..=2 {
        for z in -2_i32..=2 {
            if (x == 0 && z == 0) || (x == -1 && z == 1) {
                continue;
            }
            let hash = ((x * 73 + z * 37 + seed as i32 * 11).unsigned_abs() % 9) as f32;
            let height = 2.8 + hash * 0.42;
            let width = 1.8 + (hash % 3.0) * 0.28;
            let color = if (x + z).rem_euclid(3) == 0 {
                Color::srgb(0.42, 0.45, 0.48)
            } else if (x - z).rem_euclid(3) == 0 {
                Color::srgb(0.49, 0.39, 0.29)
            } else {
                Color::srgb(0.34, 0.39, 0.43)
            };
            let wall = materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.82,
                ..default()
            });
            let roof = materials.add(StandardMaterial {
                base_color: Color::srgb(0.15, 0.18, 0.21),
                perceptual_roughness: 0.9,
                ..default()
            });
            let position = Vec3::new(x as f32 * 5.0, height * 0.5, z as f32 * 5.0 - 9.0);
            commands.spawn((
                Mesh3d(building_mesh.clone()),
                MeshMaterial3d(wall),
                Transform::from_translation(position)
                    .with_scale(Vec3::new(width, height, width)),
            ));
            commands.spawn((
                Mesh3d(roof_mesh.clone()),
                MeshMaterial3d(roof),
                Transform::from_xyz(position.x, height + 0.04, position.z)
                    .with_scale(Vec3::new(width, 1.0, width)),
            ));
        }
    }
}

fn spawn_trees(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let trunk_mesh = meshes.add(Cuboid::new(0.3, 1.8, 0.3));
    let leaf_mesh = meshes.add(Sphere::new(1.0).mesh().uv(24, 16));
    let trunk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.15, 0.09),
        perceptual_roughness: 1.0,
        ..default()
    });
    let leaf_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.31, 0.19),
        perceptual_roughness: 1.0,
        ..default()
    });

    for i in 0..16 {
        let x = -27.0 + (i % 8) as f32 * 7.4;
        let z = if i < 8 { -27.0 } else { 27.0 };
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            Transform::from_xyz(x, 0.9, z),
        ));
        commands.spawn((
            Mesh3d(leaf_mesh.clone()),
            MeshMaterial3d(leaf_mat.clone()),
            Transform::from_xyz(x, 2.4, z).with_scale(Vec3::splat(1.55)),
        ));
    }
}

fn spawn_npcs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    count: u8,
) {
    let body_mesh = meshes.add(Capsule3d::default());
    let head_mesh = meshes.add(Sphere::new(0.34).mesh().uv(20, 12));
    let palette = [
        Color::srgb(0.20, 0.53, 0.82),
        Color::srgb(0.77, 0.55, 0.27),
        Color::srgb(0.34, 0.68, 0.48),
        Color::srgb(0.56, 0.43, 0.75),
        Color::srgb(0.72, 0.72, 0.75),
    ];

    for i in 0..count {
        let x = -10.0 + (i as f32 % 4.0) * 5.2;
        let z = 9.0 + (i as f32 / 4.0).floor() * 4.0;
        let home = Vec3::new(x, 1.0, z);
        let color = palette[i as usize % palette.len()];
        let body_mat = materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.72,
            ..default()
        });
        let head_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.57, 0.45),
            perceptual_roughness: 0.8,
            ..default()
        });
        commands.spawn((
            Mesh3d(body_mesh.clone()),
            MeshMaterial3d(body_mat),
            Transform::from_translation(home).with_scale(Vec3::new(0.72, 1.2, 0.72)),
            NpcMotion {
                home,
                phase: i as f32 * 0.7,
            },
        ));
        commands.spawn((
            Mesh3d(head_mesh.clone()),
            MeshMaterial3d(head_mat),
            Transform::from_xyz(x, 2.05, z),
        ));
    }
}

fn spawn_extra_cube(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.43, 0.19),
        metallic: 0.12,
        perceptual_roughness: 0.42,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.4, 1.4, 1.4))),
        MeshMaterial3d(material),
        Transform::from_xyz(0.0, 1.6, 0.0),
    ));
}

fn spawn_city_block(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let building_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    for x in -3_i32..=3 {
        for z in -3_i32..=3 {
            if x.abs() < 2 && z.abs() < 2 {
                continue;
            }
            let h = 2.0 + ((x * 17 + z * 29).unsigned_abs() % 12) as f32 * 0.65;
            let w = 1.6 + ((x + z).unsigned_abs() % 3) as f32 * 0.35;
            let mat = materials.add(StandardMaterial {
                base_color: Color::srgb(
                    0.24 + (h % 3.0) * 0.04,
                    0.30 + (w % 2.0) * 0.04,
                    0.36 + (h % 4.0) * 0.025,
                ),
                perceptual_roughness: 0.83,
                ..default()
            });
            commands.spawn((
                Mesh3d(building_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(x as f32 * 3.4 + 39.0, h * 0.5, z as f32 * 3.4)
                    .with_scale(Vec3::new(w, h, w)),
            ));
        }
    }
}

fn spawn_more_npcs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    count: u8,
) {
    let body_mesh = meshes.add(Capsule3d::default());
    let colors = [
        Color::srgb(0.22, 0.55, 0.82),
        Color::srgb(0.72, 0.48, 0.24),
        Color::srgb(0.28, 0.67, 0.44),
        Color::srgb(0.61, 0.42, 0.72),
    ];
    for i in 0..count {
        let x = -13.0 + i as f32 * 2.2;
        let z = 15.0 + (i % 3) as f32 * 2.0;
        let home = Vec3::new(x, 1.0, z);
        let mat = materials.add(StandardMaterial {
            base_color: colors[i as usize % colors.len()],
            perceptual_roughness: 0.76,
            ..default()
        });
        commands.spawn((
            Mesh3d(body_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(home).with_scale(Vec3::new(0.72, 1.2, 0.72)),
            NpcMotion {
                home,
                phase: 0.8 * i as f32,
            },
        ));
    }
}

fn animate_water(
    time: Res<Time>, settings: Res<VisualSettings>,
    mut water: Query<&mut Transform, With<WaterSurface>>,
) {
    for mut transform in &mut water {
        transform.translation.y = 0.24 + (time.elapsed_secs() * 0.72).sin() * 0.025 * settings.water_wave_strength;
    }
}

fn editor_camera_navigation(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut cameras: Query<&mut Transform, With<EditorCamera>>) {
    let Ok(mut transform) = cameras.single_mut() else { return; };
    let mut direction = Vec3::ZERO;
    let forward = *transform.forward();
    let right = *transform.right();
    if keys.pressed(KeyCode::KeyW) { direction += forward; }
    if keys.pressed(KeyCode::KeyS) { direction -= forward; }
    if keys.pressed(KeyCode::KeyD) { direction += right; }
    if keys.pressed(KeyCode::KeyA) { direction -= right; }
    if keys.pressed(KeyCode::KeyE) || keys.pressed(KeyCode::Space) { direction += Vec3::Y; }
    if keys.pressed(KeyCode::KeyQ) || keys.pressed(KeyCode::ControlLeft) { direction -= Vec3::Y; }
    let speed = if keys.pressed(KeyCode::ShiftLeft) { 26.0 } else { 9.0 };
    transform.translation += direction.normalize_or_zero() * speed * time.delta_secs();
}

fn apply_lighting_settings(settings: Res<VisualSettings>, mut sun: Query<&mut DirectionalLight, With<EditorSun>>) {
    if !settings.is_changed() { return; }
    for mut light in &mut sun { light.illuminance = light_consts::lux::FULL_DAYLIGHT * settings.sun_intensity; }
}

fn animate_npcs(time: Res<Time>, mut npcs: Query<(&NpcMotion, &mut Transform)>) {
    for (motion, mut transform) in &mut npcs {
        let t = time.elapsed_secs() * 0.55 + motion.phase;
        transform.translation.x = motion.home.x + t.sin() * 0.35;
        transform.translation.z = motion.home.z + (t * 0.7).cos() * 0.2;
    }
}

fn apply_camera_effects(
    settings: Res<VisualSettings>,
    mut commands: Commands,
    cameras: Query<Entity, With<EditorCamera>>,
) {
    if !settings.is_changed() {
        return;
    }
    for camera in &cameras {
        let mut entity = commands.entity(camera);
        if settings.ssao {
            let quality = match settings.ssao_quality {
                0 => ScreenSpaceAmbientOcclusionQualityLevel::Low,
                1 => ScreenSpaceAmbientOcclusionQualityLevel::Medium,
                2 => ScreenSpaceAmbientOcclusionQualityLevel::High,
                _ => ScreenSpaceAmbientOcclusionQualityLevel::Ultra,
            };
            entity.insert(ScreenSpaceAmbientOcclusion {
                quality_level: quality,
                ..default()
            });
        } else {
            entity.remove::<ScreenSpaceAmbientOcclusion>();
        }

        if settings.taa {
            entity.insert(TemporalAntiAliasing::default());
        } else {
            entity.remove::<TemporalAntiAliasing>();
        }
    }
}

fn apply_surface_presets(
    settings: Res<VisualSettings>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    terrain: Query<&MeshMaterial3d<StandardMaterial>, With<TerrainSurface>>,
    water: Query<&MeshMaterial3d<StandardMaterial>, With<WaterSurface>>,
) {
    if !settings.is_changed() {
        return;
    }

    let terrain_color = match settings.terrain {
        TerrainPreset::Alpine => Color::srgb(0.25, 0.34, 0.22),
        TerrainPreset::Tropical => Color::srgb(0.17, 0.39, 0.23),
        TerrainPreset::Desert => Color::srgb(0.60, 0.43, 0.25),
        TerrainPreset::Stylized => Color::srgb(0.24, 0.50, 0.46),
    };
    for handle in &terrain {
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.base_color = terrain_color;
            material.perceptual_roughness = match settings.material { MaterialPreset::Natural => 0.94, MaterialPreset::Stylized => 0.62, MaterialPreset::Clay => 0.88 };
            material.metallic = if settings.material == MaterialPreset::Clay { 0.0 } else { 0.04 };
        }
    }

    let (water_color, roughness, metallic) = match settings.water {
        WaterPreset::Ocean => (Color::srgba(0.025, 0.17, 0.31, 0.90), 0.10, 0.35),
        WaterPreset::Lake => (Color::srgba(0.06, 0.30, 0.43, 0.82), 0.16, 0.26),
        WaterPreset::Pool => (Color::srgba(0.10, 0.48, 0.67, 0.78), 0.12, 0.24),
        WaterPreset::Tropical => (Color::srgba(0.10, 0.68, 0.62, 0.78), 0.09, 0.22),
        WaterPreset::Lava => (Color::srgba(1.0, 0.20, 0.025, 0.94), 0.35, 0.05),
    };
    for handle in &water {
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.base_color = water_color;
            material.perceptual_roughness = roughness;
            material.metallic = metallic;
        }
    }
}

fn editor_ui(
    mut contexts: EguiContexts,
    mut editor: ResMut<EditorUi>,
    mut settings: ResMut<VisualSettings>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = egui::Color32::from_rgb(17, 22, 31);
    style.visuals.window_fill = egui::Color32::from_rgb(23, 29, 40);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(37, 47, 62);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(54, 70, 91);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(42, 116, 153);
    style.spacing.item_spacing = egui::vec2(9.0, 9.0);
    ctx.set_style_of(egui::Theme::Dark, style);

    match editor.view {
        AppView::Home => show_home(ctx, &mut editor, &mut settings),
        AppView::Editor => show_editor(
            ctx,
            &mut editor,
            &mut settings,
            &mut commands,
            &mut meshes,
            &mut materials,
        ),
    }
    Ok(())
}

fn show_home(
    ctx: &egui::Context,
    editor: &mut EditorUi,
    settings: &mut VisualSettings,
) {
    egui::Window::new("Obamasam199Engine Home")
        .fixed_pos(egui::pos2(70.0, 45.0))
        .default_size(egui::vec2(1320.0, 820.0))
        .title_bar(false)
        .resizable(false)
        .frame(egui::Frame::new().fill(egui::Color32::from_rgb(13, 18, 27)))
        .show(ctx, |ui| {
            ui.add_space(42.0);
            ui.horizontal(|ui| {
                ui.add_space(36.0);
                forge_mark(ui, 58.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Obamasam199Engine")
                            .size(35.0)
                            .strong()
                            .color(egui::Color32::from_rgb(236, 242, 250)),
                    );
                    ui.label(
                        egui::RichText::new("REAL-TIME WORLD CREATION")
                            .size(10.0)
                            .strong()
                            .color(egui::Color32::from_rgb(104, 180, 207)),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(38.0);
                    ui.label(
                        egui::RichText::new("EARLY ACCESS  •  0.1.0")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(139, 154, 174)),
                    );
                });
            });

            ui.add_space(46.0);
            ui.horizontal(|ui| {
                ui.add_space(36.0);
                ui.vertical(|ui| {
                    ui.set_width(490.0);
                    ui.label(
                        egui::RichText::new("Build worlds.\nShape the impossible.")
                            .size(34.0)
                            .strong()
                            .color(egui::Color32::from_rgb(240, 244, 250)),
                    );
                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new(
                            "A real-time 3D workspace with an editable scene, procedural environments, \
                             and a rendering stack designed to grow.",
                        )
                        .size(15.0)
                        .color(egui::Color32::from_rgb(159, 174, 194)),
                    );
                    ui.add_space(26.0);

                    if ui
                        .add_sized(
                            [245.0, 46.0],
                            egui::Button::new(
                                egui::RichText::new("＋   CREATE PROJECT")
                                    .size(14.0)
                                    .strong(),
                            ),
                        )
                        .clicked()
                    {
                        create_project(editor, settings);
                    }
                    ui.add_space(10.0);
                    if ui
                        .add_sized(
                            [245.0, 42.0],
                            egui::Button::new("↗   OPEN PROJECT"),
                        )
                        .clicked()
                    {
                        open_project(editor, settings);
                    }
                    ui.add_space(10.0);
                    if ui
                        .add_sized(
                            [245.0, 42.0],
                            egui::Button::new("▶   LAUNCH DEMO WORLD"),
                        )
                        .clicked()
                    {
                        editor.project_name = "Obamasam199Engine Demo World".to_string();
                        editor.project_path = None;
                        *settings = VisualSettings::default();
                        editor.view = AppView::Editor;
                        editor.status = "Demo world loaded".to_string();
                    }
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(&editor.status)
                            .size(11.0)
                            .color(egui::Color32::from_rgb(126, 161, 180)),
                    );
                });

                ui.add_space(45.0);
                ui.vertical(|ui| {
                    ui.set_min_width(370.0);
                    ui.group(|ui| {
                        ui.set_min_width(360.0);
                        ui.label(
                            egui::RichText::new("START HERE")
                                .size(11.0)
                                .strong()
                                .color(egui::Color32::from_rgb(105, 183, 211)),
                        );
                        ui.add_space(12.0);
                        home_feature(ui, "◈", "Scene editor", "A live 3D viewport with a scene hierarchy and inspector.");
                        home_feature(ui, "△", "World builder", "Terrain, water, buildings, foliage and NPC placeholders.");
                        home_feature(ui, "◉", "Rendering controls", "Quality profiles, SSAO, temporal AA and material presets.");
                    });
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new(
                            "The demo is a starter scene, not a finished AAA engine. \
                             Features marked as experimental or planned are not active yet.",
                        )
                        .size(11.0)
                        .color(egui::Color32::from_rgb(130, 143, 161)),
                    );
                });
            });

            ui.add_space(58.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_space(38.0);
                ui.label(
                    egui::RichText::new("Obamasam199Engine ENGINE")
                        .strong()
                        .color(egui::Color32::from_rgb(135, 153, 174)),
                );
                ui.label(
                    egui::RichText::new("  •  Rust + Bevy 0.20  •  Windows build")
                        .color(egui::Color32::from_rgb(110, 127, 148)),
                );
            });
        });
}

fn home_feature(ui: &mut egui::Ui, icon: &str, title: &str, detail: &str) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(icon)
                .size(23.0)
                .color(egui::Color32::from_rgb(93, 190, 216)),
        );
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).strong());
            ui.label(
                egui::RichText::new(detail)
                    .size(11.5)
                    .color(egui::Color32::from_rgb(147, 162, 181)),
            );
        });
    });
    ui.add_space(8.0);
}

fn show_editor(
    ctx: &egui::Context,
    editor: &mut EditorUi,
    settings: &mut VisualSettings,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    egui::Window::new("Obamasam199Engine Toolbar")
        .fixed_pos(egui::pos2(0.0, 0.0))
        .default_width(1600.0)
        .title_bar(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                forge_mark(ui, 28.0);
                ui.label(egui::RichText::new("Obamasam199Engine").strong().size(16.0));
                ui.separator();
                if ui.button("⌂  HUB").clicked() {
                    editor.view = AppView::Home;
                }
                ui.label(
                    egui::RichText::new(" / ")
                        .color(egui::Color32::from_rgb(100, 119, 139)),
                );
                ui.label(
                    egui::RichText::new(&editor.project_name)
                        .color(egui::Color32::from_rgb(192, 207, 223)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("SAVE  Ctrl+S").clicked() {
                        save_current_project(editor, settings);
                    }
                    ui.label(
                        egui::RichText::new("●  EDITOR")
                            .size(10.0)
                            .color(egui::Color32::from_rgb(108, 196, 156)),
                    );
                });
            });
        });

    let mut add_cube = false;
    let mut add_sphere = false;
    let mut add_cylinder = false;
    let mut add_city = false;
    let mut add_npcs = false;

    egui::Window::new("Scene Hierarchy")
        .default_pos(egui::pos2(8.0, 60.0))
        .default_width(218.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("SCENE")
                        .strong()
                        .size(11.0)
                        .color(egui::Color32::from_rgb(125, 181, 204)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("⋯");
                });
            });
            ui.separator();
            scene_row(ui, "▦", "World");
            scene_row(ui, "△", "Terrain");
            scene_row(ui, "≈", "Water");
            scene_row(ui, "▤", "Town generator");
            scene_row(ui, "♙", "NPC population");
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new("CREATE")
                    .strong()
                    .size(10.0)
                    .color(egui::Color32::from_rgb(125, 181, 204)),
            );
            if ui.button("＋  Add cube").clicked() { add_cube = true; }
            if ui.button("◉  Add sphere").clicked() { add_sphere = true; }
            if ui.button("⬭  Add cylinder").clicked() { add_cylinder = true; }
            if ui.button("▤  Generate town block").clicked() {
                add_city = true;
            }
            if ui.button("♙  Add NPC group").clicked() {
                add_npcs = true;
            }
            ui.add_space(18.0);
            ui.label(
                egui::RichText::new("WORKSPACE")
                    .strong()
                    .size(10.0)
                    .color(egui::Color32::from_rgb(125, 181, 204)),
            );
            let tabs = [
                (InspectorTab::Scene, "◈  Scene"),
                (InspectorTab::Terrain, "△  Terrain"),
                (InspectorTab::Water, "≈  Water"),
                (InspectorTab::Materials, "◉  Materials"),
                (InspectorTab::Characters, "♙  Characters"),
                (InspectorTab::Graphics, "✧  Graphics"),
            ];
            for (tab, label) in tabs {
                if ui.selectable_label(editor.tab == tab, label).clicked() {
                    editor.tab = tab;
                }
            }
        });

    egui::Window::new("Inspector")
        .default_pos(egui::pos2(1288.0, 60.0))
        .default_width(286.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("INSPECTOR")
                    .strong()
                    .size(11.0)
                    .color(egui::Color32::from_rgb(125, 181, 204)),
            );
            ui.separator();
            match editor.tab {
                InspectorTab::Scene => {
                    ui.heading("World");
                    ui.label("Starter environment");
                    ui.add_space(12.0);
                    ui.label("Scene objects");
                    ui.label("• Terrain base and hill forms");
                    ui.label("• Water surface");
                    ui.label("• Procedural town block");
                    ui.label("• Foliage and NPC population");
                    ui.add_space(12.0);
                    ui.label("Use the Create tools in the left panel to add objects.");
                }
                InspectorTab::Terrain => {
                    ui.heading("Terrain creator");
                    ui.label("Environment preset");
                    preset_button(ui, &mut settings.terrain, TerrainPreset::Alpine, "Alpine");
                    preset_button(ui, &mut settings.terrain, TerrainPreset::Tropical, "Tropical");
                    preset_button(ui, &mut settings.terrain, TerrainPreset::Desert, "Desert");
                    preset_button(ui, &mut settings.terrain, TerrainPreset::Stylized, "Stylized");
                    ui.add_space(10.0);
                    ui.add(egui::Slider::new(&mut settings.terrain_detail, 16..=128).text("Detail target"));
                    ui.label("Detail target is stored in the project settings; the full sculpt/LOD tool is a later milestone.");
                }
                InspectorTab::Water => {
                    ui.heading("Water system");
                    preset_button(ui, &mut settings.water, WaterPreset::Ocean, "Ocean");
                    preset_button(ui, &mut settings.water, WaterPreset::Lake, "Lake");
                    preset_button(ui, &mut settings.water, WaterPreset::Pool, "Pool");
                    preset_button(ui, &mut settings.water, WaterPreset::Tropical, "Tropical");
                    preset_button(ui, &mut settings.water, WaterPreset::Lava, "Lava look");
                    ui.add_space(10.0);
                    ui.add(egui::Slider::new(&mut settings.water_wave_strength, 0.0..=3.0).text("Wave strength"));
                    ui.label("The current demo uses a translucent animated surface. Underwater optics, buoyancy and fluid simulation are not implemented yet.");
                }
                InspectorTab::Materials => {
                    ui.heading("Material studio");
                    preset_button(ui, &mut settings.material, MaterialPreset::Natural, "Natural PBR");
                    preset_button(ui, &mut settings.material, MaterialPreset::Stylized, "Stylized");
                    preset_button(ui, &mut settings.material, MaterialPreset::Clay, "Clay preview");
                    ui.add_space(10.0);
                    ui.label("A procedural texture graph and noise-based texture exporter are planned.");
                }
                InspectorTab::Characters => {
                    ui.heading("NPC population");
                    ui.add(egui::Slider::new(&mut settings.npc_count, 1..=32).text("NPC spawn count"));
                    ui.label("Starter archetypes: residents, workers, guards, visitors and wanderers.");
                    ui.add_space(8.0);
                    ui.label("NPC models and animation sets will be importable in a later character pipeline.");
                    if ui.button("＋  Spawn NPC group").clicked() {
                        add_npcs = true;
                    }
                }
                InspectorTab::Graphics => {
                    ui.heading("Graphics settings");
                    ui.label("Quality profile");
                    quality_button(ui, settings, QualityPreset::Performance, "Performance");
                    quality_button(ui, settings, QualityPreset::Balanced, "Balanced");
                    quality_button(ui, settings, QualityPreset::Cinematic, "Cinematic");
                    quality_button(ui, settings, QualityPreset::Stylized, "Stylized");
                    quality_button(ui, settings, QualityPreset::Custom, "Custom");
                    ui.separator();
                    ui.checkbox(&mut settings.ssao, "Screen-space ambient occlusion");
                    ui.checkbox(&mut settings.taa, "Temporal anti-aliasing");
                    ui.checkbox(&mut settings.fog, "Atmospheric fog (preview)");
                    ui.add(egui::Slider::new(&mut settings.ssao_quality, 0..=3).text("SSAO quality"));
                    ui.add(egui::Slider::new(&mut settings.sun_intensity, 0.05..=2.0).text("Sun intensity"));
                    ui.separator();
                    ui.label(
                        egui::RichText::new("Ray tracing / upscalers")
                            .strong()
                            .color(egui::Color32::from_rgb(125, 181, 204)),
                    );
                    ui.label("Bevy Solari path tracing is an optional experimental backend. GPU feature detection and its editor toggle are not wired in this build.");
                    ui.label("DLSS / FSR / XeSS require separate SDK integrations; they are not presented as active here.");
                    ui.label("SSR and SSGI are not implemented in this build.");
                    if ui.button("Use custom settings").clicked() {
                        settings.quality = QualityPreset::Custom;
                    }
                }
            }
        });

    egui::Window::new("Status")
        .default_pos(egui::pos2(250.0, 900.0))
        .default_width(900.0)
        .title_bar(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("●")
                        .color(egui::Color32::from_rgb(103, 202, 150)),
                );
                ui.label(
                    egui::RichText::new(&editor.status)
                        .size(10.0)
                        .color(egui::Color32::from_rgb(151, 166, 185)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("Obamasam199Engine 0.1.0  •  REAL-TIME VIEWPORT")
                            .size(10.0)
                            .color(egui::Color32::from_rgb(111, 129, 150)),
                    );
                });
            });
        });

    egui::Window::new("Scene Viewport")
        .default_pos(egui::pos2(245.0, 65.0))
        .default_size(egui::vec2(1025.0, 790.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("VIEWPORT")
                        .strong()
                        .size(11.0)
                        .color(egui::Color32::from_rgb(154, 190, 207)),
                );
                ui.label(
                    egui::RichText::new("Perspective  •  Lit  •  Realtime")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(137, 155, 175)),
                );
            });
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(
                    egui::RichText::new("Scene editing, camera orbit controls and transform gizmos are being expanded.")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(135, 153, 173)),
                );
            });
        });

    if add_cube {
        spawn_extra_cube(commands, meshes, materials);
        editor.status = "Cube added to the scene".to_string();
    }
    if add_sphere {
        let mat = materials.add(StandardMaterial { base_color: Color::srgb(0.18, 0.58, 0.82), metallic: 0.18, perceptual_roughness: 0.28, ..default() });
        commands.spawn((Mesh3d(meshes.add(Sphere::new(0.85).mesh().uv(32, 20))), MeshMaterial3d(mat), Transform::from_xyz(2.2, 1.1, 0.0)));
        editor.status = "Sphere added to the scene".to_string();
    }
    if add_cylinder {
        let mat = materials.add(StandardMaterial { base_color: Color::srgb(0.78, 0.38, 0.16), metallic: 0.12, perceptual_roughness: 0.38, ..default() });
        commands.spawn((Mesh3d(meshes.add(Cylinder::new(0.65, 1.8))), MeshMaterial3d(mat), Transform::from_xyz(-2.2, 0.9, 0.0)));
        editor.status = "Cylinder added to the scene".to_string();
    }
    if add_city {
        spawn_city_block(commands, meshes, materials);
        editor.status = "Procedural town block generated".to_string();
    }
    if add_npcs {
        spawn_more_npcs(commands, meshes, materials, settings.npc_count);
        editor.status = "NPC group spawned".to_string();
    }
}

fn scene_row(ui: &mut egui::Ui, icon: &str, name: &str) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(icon)
                .color(egui::Color32::from_rgb(108, 180, 204)),
        );
        ui.label(name);
    });
}

fn preset_button<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    current: &mut T,
    value: T,
    label: &str,
) {
    if ui.selectable_label(*current == value, label).clicked() {
        *current = value;
    }
}

fn quality_button(
    ui: &mut egui::Ui,
    settings: &mut VisualSettings,
    quality: QualityPreset,
    label: &str,
) {
    if ui.selectable_label(settings.quality == quality, label).clicked() {
        settings.quality = quality;
        match quality {
            QualityPreset::Performance => {
                settings.ssao = false;
                settings.taa = false;
                settings.fog = false;
                settings.ssao_quality = 0;
            }
            QualityPreset::Balanced => {
                settings.ssao = true;
                settings.taa = true;
                settings.fog = true;
                settings.ssao_quality = 1;
            }
            QualityPreset::Cinematic => {
                settings.ssao = true;
                settings.taa = true;
                settings.fog = true;
                settings.ssao_quality = 3;
            }
            QualityPreset::Stylized => {
                settings.ssao = true;
                settings.taa = true;
                settings.fog = false;
                settings.material = MaterialPreset::Stylized;
            }
            QualityPreset::Custom => {}
        }
    }
}

fn forge_mark(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        egui::CornerRadius::same(9),
        egui::Color32::from_rgb(39, 117, 148),
    );
    let inset = size * 0.24;
    let left = rect.left() + inset;
    let right = rect.right() - inset;
    let top = rect.top() + inset;
    let mid = rect.center().y;
    let bottom = rect.bottom() - inset;
    let stroke = egui::Stroke::new((size * 0.085).max(1.5), egui::Color32::WHITE);
    painter.line_segment(
        [egui::pos2(left, top), egui::pos2(right, top)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(left, top), egui::pos2(left, bottom)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(left, mid), egui::pos2(right * 0.88, mid)],
        stroke,
    );
}

fn create_project(editor: &mut EditorUi, settings: &VisualSettings) {
    let Some(folder) = rfd::FileDialog::new()
        .set_title("Choose a folder for your Obamasam199Engine project")
        .pick_folder()
    else {
        return;
    };

    let name = folder
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("New World")
        .to_string();
    let project_file = folder.join("project.obama199");

    let result = (|| -> Result<(), String> {
        std::fs::create_dir_all(folder.join("Assets")).map_err(|error| error.to_string())?;
        std::fs::create_dir_all(folder.join("Scenes")).map_err(|error| error.to_string())?;
        write_project(&project_file, &name, settings)
    })();

    match result {
        Ok(()) => {
            editor.project_name = name;
            editor.project_path = Some(project_file);
            editor.view = AppView::Editor;
            editor.status = "New project created".to_string();
        }
        Err(error) => editor.status = format!("Could not create project: {error}"),
    }
}

fn open_project(editor: &mut EditorUi, settings: &mut VisualSettings) {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Open a Obamasam199Engine project")
        .add_filter("Obamasam199Engine project", &["obama199"])
        .pick_file()
    else {
        return;
    };

    match std::fs::read_to_string(&path) {
        Ok(contents) => match serde_json::from_str::<ForgeProject>(&contents) {
            Ok(project) if project.format_version <= 1 => {
                editor.project_name = project.name;
                editor.project_path = Some(path);
                *settings = project.settings;
                editor.view = AppView::Editor;
                editor.status = "Project loaded".to_string();
            }
            Ok(_) => editor.status = "This project was created by a newer Obamasam199Engine version".to_string(),
            Err(error) => editor.status = format!("Project file is invalid: {error}"),
        },
        Err(error) => editor.status = format!("Could not read project: {error}"),
    }
}

fn save_current_project(editor: &mut EditorUi, settings: &VisualSettings) {
    let Some(path) = editor.project_path.clone() else {
        editor.status = "Demo session: use Create Project to save your own world".to_string();
        return;
    };

    match write_project(&path, &editor.project_name, settings) {
        Ok(()) => editor.status = "Project saved".to_string(),
        Err(error) => editor.status = format!("Save failed: {error}"),
    }
}

fn write_project(
    path: &PathBuf,
    name: &str,
    settings: &VisualSettings,
) -> Result<(), String> {
    let project = ForgeProject {
        format_version: 1,
        name: name.to_string(),
        settings: *settings,
    };
    let json = serde_json::to_string_pretty(&project).map_err(|error| error.to_string())?;
    std::fs::write(path, json).map_err(|error| error.to_string())
}
