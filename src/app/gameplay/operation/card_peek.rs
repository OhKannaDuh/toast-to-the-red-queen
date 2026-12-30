use bevy::{
    asset::Handle,
    ecs::{
        component::Component,
        hierarchy::{ChildOf, ChildSpawnerCommands},
        observer::On,
        query::{With, Without},
        system::{Commands, Query, Res},
    },
    image::Image,
    picking::{
        Pickable,
        events::{PointerCancel, PointerPress, PointerRelease},
    },
    state::state_scoped::DespawnOnExit,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, BorderColor, Display, FlexDirection, JustifyContent, Node,
        UiRect, Val, ZIndex,
        widget::{ImageNode, Text},
    },
    ui_widgets::Button,
    utils::default,
};

use crate::app::{
    data::round::RoundData, ext::StringExt, i18n::OperationI18N, states::round::RoundState,
    theme::Theme, ui::UiSlots,
};

#[derive(Component)]
struct PeekOverlay;

#[derive(Component)]
struct PeekCardImage;

pub(super) fn spawn_card_peek_bar(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    t: OperationI18N,
) {
    // Shared full-screen hold-to-peek overlay
    commands
        .spawn((
            ChildOf(slots.overlay),
            PeekOverlay,
            DespawnOnExit(RoundState::Operation),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::None,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::new(Val::Px(20.0), Val::Px(20.0), Val::Px(20.0), Val::Px(76.0)),
                ..default()
            },
            BackgroundColor(Theme::CARBON),
            Pickable::IGNORE,
        ))
        .with_child((
            PeekCardImage,
            ImageNode::new(data.role_card_front.clone()),
            Node {
                width: Val::Percent(100.0),
                max_width: Val::Percent(100.0),
                max_height: Val::Vh(78.0),
                min_width: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_shrink: 1.0,
                aspect_ratio: Some(63.5 / 88.9),
                ..default()
            },
            Pickable::IGNORE,
        ));

    // Equal-width bottom thumb bar on every player's screen
    commands
        .spawn((
            ChildOf(slots.bottom),
            DespawnOnExit(RoundState::Operation),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(8.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(12.0)),
                ..default()
            },
            ZIndex(60),
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            spawn_peek_chip(
                bar,
                &t.clearance_label().upper(),
                data.role_card_front.clone(),
                63.5 / 88.9,
            );
            spawn_peek_chip(
                bar,
                &t.protocol_label().upper(),
                data.protocol_image.clone(),
                50.0 / 75.0,
            );
            spawn_peek_chip(
                bar,
                &t.operation_label().upper(),
                data.operation_image.clone(),
                63.5 / 88.9,
            );
        });
}

fn spawn_peek_chip(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    handle: Handle<Image>,
    aspect_ratio: f32,
) {
    parent
        .spawn((
            Button,
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_width: Val::Px(0.0),
                min_height: Val::Px(44.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(4.0), Val::Px(10.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Theme::CARBON),
            BorderColor::all(Theme::NEWSPRINT),
        ))
        .observe(
            move |_: On<PointerPress>,
                  mut overlay: Query<&mut Node, (With<PeekOverlay>, Without<PeekCardImage>)>,
                  mut card: Query<
                (&mut ImageNode, &mut Node),
                (With<PeekCardImage>, Without<PeekOverlay>),
            >| {
                if let Ok((mut img, mut card_node)) = card.single_mut() {
                    img.image = handle.clone();
                    card_node.aspect_ratio = Some(aspect_ratio);
                }
                if let Ok(mut node) = overlay.single_mut() {
                    node.display = Display::Flex;
                }
            },
        )
        .observe(hide_overlay)
        .observe(hide_overlay_on_cancel)
        .with_child((
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(Theme::NEWSPRINT),
            Pickable::IGNORE,
        ));
}

fn hide_overlay(_: On<PointerRelease>, mut overlay: Query<&mut Node, With<PeekOverlay>>) {
    if let Ok(mut node) = overlay.single_mut() {
        node.display = Display::None;
    }
}

fn hide_overlay_on_cancel(_: On<PointerCancel>, mut overlay: Query<&mut Node, With<PeekOverlay>>) {
    if let Ok(mut node) = overlay.single_mut() {
        node.display = Display::None;
    }
}
