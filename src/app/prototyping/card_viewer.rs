use std::f32::consts::PI;

use bevy::{
    camera_controller::free_camera::{FreeCamera, FreeCameraPlugin},
    picking::prelude::*,
    prelude::*,
};

use crate::app::{
    data::{operation::OperationAssets, protocol::ProtocolAssets, role::RoleAssets},
    states::app::AppStateAppExt,
};

// Poker size (63.5 x 88.9 mm) for Role and Operation; slip size (50 x 75 mm) for Protocol
const POKER_SIZE: Vec2 = Vec2::new(0.635, 0.889);
const PROTOCOL_SIZE: Vec2 = Vec2::new(0.50, 0.75);
// Tiny Z offset so front and back planes never z-fight when orbiting
const HALF_THICKNESS: f32 = 0.002;
const POKER_SPACING: f32 = 0.85;
const PROTOCOL_SPACING: f32 = 0.70;
const FLIP_SPEED: f32 = 10.0;

#[derive(Component, Default)]
struct FlipCard {
    face_down: bool,
}

pub struct CardViewerPlugin;
impl Plugin for CardViewerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((FreeCameraPlugin, MeshPickingPlugin))
            .add_systems(Update, animate_card_flips)
            .on_enter_app_in_game(
                (
                    spawn_camera_and_light,
                    spawn_role_cards,
                    spawn_operation_cards,
                    spawn_protocol_cards,
                )
                    .chain(),
            );
    }
}

fn on_card_click(mut click: On<PointerClick>, mut cards: Query<&mut FlipCard>) {
    if click.button != PointerButton::Primary {
        return;
    }

    if let Ok(mut card) = cards.get_mut(click.entity) {
        card.face_down = !card.face_down;
        click.propagate(false);
    }
}

fn animate_card_flips(time: Res<Time>, mut cards: Query<(&FlipCard, &mut Transform)>) {
    let blend = 1.0 - (-FLIP_SPEED * time.delta_secs()).exp();

    for (card, mut transform) in &mut cards {
        let target_angle = if card.face_down { PI } else { 0.0 };
        let target = Quat::from_rotation_y(target_angle);
        transform.rotation = transform.rotation.slerp(target, blend);
    }
}

fn spawn_camera_and_light(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 4.4).looking_at(Vec3::ZERO, Vec3::Y),
        FreeCamera {
            sensitivity: 0.2,
            friction: 25.0,
            walk_speed: 2.5,
            run_speed: 6.0,
            ..default()
        },
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 8_000.0,
            ..default()
        },
        Transform::from_xyz(2.0, 3.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 5_000.0,
            ..default()
        },
        Transform::from_xyz(-2.0, 2.0, -4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spawn_card_row(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    size: Vec2,
    spacing: f32,
    y: f32,
    back: Handle<Image>,
    fronts: Vec<Handle<Image>>,
) {
    let card_mesh = meshes.add(Rectangle::new(size.x, size.y));
    let back_material = materials.add(StandardMaterial {
        base_color_texture: Some(back),
        perceptual_roughness: 0.85,
        unlit: true,
        ..default()
    });

    let center = (fronts.len().saturating_sub(1) as f32) * 0.5;

    for (index, front_handle) in fronts.into_iter().enumerate() {
        let x = (index as f32 - center) * spacing;

        let front_material = materials.add(StandardMaterial {
            base_color_texture: Some(front_handle),
            perceptual_roughness: 0.85,
            unlit: true,
            ..default()
        });

        commands
            .spawn((
                FlipCard::default(),
                Transform::from_xyz(x, y, 0.0),
                Visibility::default(),
            ))
            .observe(on_card_click)
            .with_children(|card| {
                card.spawn((
                    Mesh3d(card_mesh.clone()),
                    MeshMaterial3d(front_material),
                    Transform::from_xyz(0.0, 0.0, HALF_THICKNESS),
                ));

                card.spawn((
                    Mesh3d(card_mesh.clone()),
                    MeshMaterial3d(back_material.clone()),
                    Transform::from_xyz(0.0, 0.0, -HALF_THICKNESS)
                        .with_rotation(Quat::from_rotation_y(PI)),
                ));
            });
    }
}

pub fn spawn_role_cards(
    mut commands: Commands,
    role_assets: Res<RoleAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let fronts = vec![
        role_assets.red_queen_front().clone(),
        role_assets.red_agent_front().clone(),
        role_assets.operative_front().clone(),
    ];

    spawn_card_row(
        &mut commands,
        &mut meshes,
        &mut materials,
        POKER_SIZE,
        POKER_SPACING,
        1.15,
        role_assets.back().clone(),
        fronts,
    );
}

pub fn spawn_operation_cards(
    mut commands: Commands,
    operation_assets: Res<OperationAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut entries: Vec<_> = operation_assets.iter().collect();
    entries.sort_by_key(|(name, _)| *name);
    let fronts = entries
        .into_iter()
        .map(|(_, handle)| handle.clone())
        .collect();

    spawn_card_row(
        &mut commands,
        &mut meshes,
        &mut materials,
        POKER_SIZE,
        POKER_SPACING,
        0.0,
        operation_assets.back().clone(),
        fronts,
    );
}

pub fn spawn_protocol_cards(
    mut commands: Commands,
    protocol_assets: Res<ProtocolAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut entries: Vec<_> = protocol_assets.iter().collect();
    entries.sort_by_key(|(name, _)| *name);
    let fronts = entries
        .into_iter()
        .map(|(_, handle)| handle.clone())
        .collect();

    spawn_card_row(
        &mut commands,
        &mut meshes,
        &mut materials,
        PROTOCOL_SIZE,
        PROTOCOL_SPACING,
        -1.05,
        protocol_assets.back().clone(),
        fronts,
    );
}
