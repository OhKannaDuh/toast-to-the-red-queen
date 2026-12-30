use bevy::{
    asset::Handle,
    color::Color,
    ecs::{
        bundle::Bundle,
        hierarchy::{ChildOf, ChildSpawnerCommands},
        system::{Commands, EntityCommands},
    },
    image::Image,
    picking::Pickable,
    state::state_scoped::DespawnOnExit,
    text::{FontSize, Justify, TextColor, TextFont, TextLayout},
    ui::prelude::*,
    ui_widgets::Button,
    utils::default,
};
use dawns_states::TransitionableState;

use crate::app::{states::round::RoundState, ui::UiSlots};

pub struct Theme;
impl Theme {
    pub const NEWSPRINT: Color = Color::srgb_u8(0xF2, 0xEB, 0xD9);
    pub const CRIMSON: Color = Color::srgb_u8(0xB9, 0x1C, 0x1C);
    pub const CARBON: Color = Color::srgb_u8(0x14, 0x14, 0x14);

    pub fn text(parent: &mut ChildSpawnerCommands, label: &str) {
        RedQueenText::spawn_default(parent, label);
    }

    pub fn body_node(slots: &UiSlots, state: RoundState) -> impl Bundle {
        (
            ChildOf(slots.body),
            DespawnOnExit(state),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                row_gap: Val::Px(24.0),
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            Pickable::IGNORE,
        )
    }

    pub fn bottom_node(slots: &UiSlots, state: RoundState) -> impl Bundle {
        (
            ChildOf(slots.bottom),
            DespawnOnExit(state),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                ..default()
            },
            Pickable::IGNORE,
        )
    }

    pub fn card_image_node(handle: Handle<Image>, aspect_ratio: f32) -> impl Bundle {
        (
            ImageNode::new(handle),
            Node {
                width: Val::Percent(100.0),
                max_width: Val::Percent(100.0),
                max_height: Val::Vh(55.0),
                min_width: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_shrink: 1.0,
                aspect_ratio: Some(aspect_ratio),
                ..default()
            },
        )
    }

    pub fn operation_card_node(handle: Handle<Image>) -> impl Bundle {
        Self::card_image_node(handle, 63.5 / 88.9)
    }

    pub fn protocol_card_node(handle: Handle<Image>) -> impl Bundle {
        Self::card_image_node(handle, 50.0 / 75.0)
    }

    pub fn role_card_node(handle: Handle<Image>) -> impl Bundle {
        Self::card_image_node(handle, 63.5 / 88.9)
    }

    fn spawn_button(parent: &mut ChildSpawnerCommands, label: &str, margin: UiRect) {
        parent
            .spawn((
                Button,
                Node {
                    margin,
                    padding: UiRect::axes(Val::Px(28.0), Val::Px(14.0)),
                    border: UiRect::all(Val::Px(3.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(Self::CRIMSON),
                BorderColor::all(Self::CARBON),
            ))
            .observe(RoundState::advance_on_click)
            .with_child((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(22.0),
                    ..default()
                },
                TextColor(Self::NEWSPRINT),
                Pickable::IGNORE,
            ));
    }

    pub fn bottom_button(parent: &mut ChildSpawnerCommands, label: &str) {
        Self::spawn_button(parent, label, UiRect::top(Val::Auto));
    }
}

pub struct RedQueenText {
    size_px: f32,
    color: Color,
}

impl Default for RedQueenText {
    fn default() -> Self {
        Self {
            size_px: 18.0,
            color: Theme::NEWSPRINT,
        }
    }
}

#[allow(dead_code)]
impl RedQueenText {
    pub fn new(size_px: f32, color: Color) -> Self {
        Self { size_px, color }
    }

    pub fn with_size(mut self, size_px: f32) -> Self {
        self.size_px = size_px;
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn spawn_default(parent: &mut ChildSpawnerCommands, text: &str) {
        Self::default().spawn(parent, text);
    }

    pub fn spawn(&self, parent: &mut ChildSpawnerCommands, text: &str) {
        parent.spawn((
            Text::new(text),
            TextFont {
                font_size: FontSize::Px(self.size_px),
                ..default()
            },
            TextColor(self.color),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ));
    }
}

pub trait UiSpawnerExt {
    fn text(&mut self, label: &str) -> &mut Self;

    fn bottom_button(&mut self, label: &str) -> &mut Self;

    fn role_card(&mut self, handle: Handle<Image>) -> EntityCommands<'_>;

    fn protocol_card(&mut self, handle: Handle<Image>) -> EntityCommands<'_>;

    fn operation_card(&mut self, handle: Handle<Image>) -> EntityCommands<'_>;
}

impl UiSpawnerExt for ChildSpawnerCommands<'_> {
    fn bottom_button(&mut self, label: &str) -> &mut Self {
        Theme::bottom_button(self, label);
        self
    }

    fn text(&mut self, label: &str) -> &mut Self {
        Theme::text(self, label);
        self
    }

    fn role_card(&mut self, handle: Handle<Image>) -> EntityCommands<'_> {
        self.spawn(Theme::role_card_node(handle))
    }

    fn operation_card(&mut self, handle: Handle<Image>) -> EntityCommands<'_> {
        self.spawn(Theme::operation_card_node(handle))
    }

    fn protocol_card(&mut self, handle: Handle<Image>) -> EntityCommands<'_> {
        self.spawn(Theme::protocol_card_node(handle))
    }
}

pub trait ThemeUiCommandsExt {
    fn ui_body(&mut self, slots: &UiSlots, state: RoundState) -> EntityCommands<'_>;
    fn ui_bottom(&mut self, slots: &UiSlots, state: RoundState) -> EntityCommands<'_>;
}

impl ThemeUiCommandsExt for Commands<'_, '_> {
    fn ui_body(&mut self, slots: &UiSlots, state: RoundState) -> EntityCommands<'_> {
        self.spawn(Theme::body_node(slots, state))
    }

    fn ui_bottom(&mut self, slots: &UiSlots, state: RoundState) -> EntityCommands<'_> {
        self.spawn(Theme::bottom_node(slots, state))
    }
}
