use bevy::{
    app::{App, Plugin, Startup},
    ecs::{
        component::Component,
        entity::Entity,
        hierarchy::Children,
        message::MessageReader,
        query::{Changed, With},
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res},
    },
    input::{
        mouse::{MouseScrollUnit, MouseWheel},
        touch::Touches,
    },
    picking::Pickable,
    ui::{
        AlignItems, ComputedNode, FlexDirection, JustifyContent, Node, Overflow, PositionType,
        ScrollPosition, Val, ZIndex,
    },
    utils::default,
};

use crate::app::ext::AppSystemsExt;

#[derive(Component)]
pub struct BodyScroll;

#[derive(Resource, Clone, Copy)]
pub struct UiSlots {
    pub top: Entity,
    pub body: Entity,
    pub bottom: Entity,
    pub overlay: Entity,
}

pub struct UiRootPlugin;
impl Plugin for UiRootPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ui_root);
        app.on_update((reset_body_scroll, scroll_body_slot).chain());
    }
}

fn spawn_ui_root(mut commands: Commands) {
    let mut top = Entity::PLACEHOLDER;
    let mut body = Entity::PLACEHOLDER;
    let mut bottom = Entity::PLACEHOLDER;
    let mut overlay = Entity::PLACEHOLDER;

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            // Auto-sized header slot (0px tall when empty, e.g. on MainMenu)
            top = root
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();

            // Main screen slot: stretches to fill whatever height remains
            body = root
                .spawn((
                    BodyScroll,
                    ScrollPosition::default(),
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(0.0),
                        overflow: Overflow::scroll_y(),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();

            // Auto-sized footer slot (holds the bottom peek bar during Operation)
            bottom = root
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();

            // Full-screen modal/peek slot above everything else
            overlay = root
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        ..default()
                    },
                    ZIndex(50),
                    Pickable::IGNORE,
                ))
                .id();
        });

    commands.insert_resource(UiSlots {
        top,
        body,
        bottom,
        overlay,
    });
}

fn scroll_body_slot(
    mut wheel: MessageReader<MouseWheel>,
    touches: Res<Touches>,
    mut body_q: Query<(&mut ScrollPosition, &ComputedNode), With<BodyScroll>>,
) {
    let Ok((mut scroll, computed)) = body_q.single_mut() else {
        return;
    };

    let mut delta_y = 0.0;

    for ev in wheel.read() {
        delta_y -= match ev.unit {
            MouseScrollUnit::Line => ev.y * 28.0,
            MouseScrollUnit::Pixel => ev.y,
        };
    }

    for touch in touches.iter() {
        // Dragging a finger upward scrolls down into lower content
        delta_y -= touch.delta().y;
    }

    if delta_y == 0.0 {
        return;
    }

    let max_scroll =
        (computed.content_size().y - computed.size().y).max(0.0) * computed.inverse_scale_factor();
    scroll.y = (scroll.y + delta_y).clamp(0.0, max_scroll);
}

fn reset_body_scroll(
    mut body_q: Query<&mut ScrollPosition, (With<BodyScroll>, Changed<Children>)>,
) {
    if let Ok(mut scroll) = body_q.single_mut() {
        scroll.x = 0.0;
        scroll.y = 0.0;
    }
}
