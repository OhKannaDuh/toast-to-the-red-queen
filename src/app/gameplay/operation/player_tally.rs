use bevy::{
    ecs::{
        component::Component,
        hierarchy::ChildSpawnerCommands,
        observer::On,
        resource::Resource,
        system::{Commands, Query, ResMut},
    },
    picking::{Pickable, events::PointerClick},
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, BorderColor, FlexDirection, JustifyContent, Node, UiRect, Val,
        widget::Text,
    },
    ui_widgets::Button,
    utils::default,
};

use crate::app::{data::round::RoundData, gameplay::RunningOperationData, theme::Theme};

#[derive(Debug, Clone, Resource, Default)]
pub(super) struct PlayerTallies(Vec<u32>);

impl PlayerTallies {
    pub fn all(&self) -> &[u32] {
        &self.0
    }

    pub fn from_running_operation(running_op: &RunningOperationData) -> Self {
        Self(running_op.tallies.clone())
    }
}

#[derive(Component)]
struct TallyValue(usize);

pub(super) fn spawn_tally_section(
    parent: &mut ChildSpawnerCommands,
    data: &RoundData,
    tallies: &PlayerTallies,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            for (seat_index, (name, _)) in data.player_info.iter().enumerate() {
                let tally_value = tallies.all().get(seat_index).copied().unwrap_or(0);

                spawn_tally_row(root, seat_index, name, tally_value);
            }
        });
}

fn spawn_tally_row(
    parent: &mut ChildSpawnerCommands,
    seat_index: usize,
    name: &str,
    tally_value: u32,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                max_width: Val::Px(340.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Theme::CARBON),
            BorderColor::all(Theme::NEWSPRINT),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(name),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Theme::NEWSPRINT),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));

            row.spawn((
                TallyValue(seat_index),
                Text::new(format!("[ {} ]", tally_value)),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Theme::NEWSPRINT),
                Pickable::IGNORE,
            ));

            spawn_step_button(row, seat_index, "-", -1);
            spawn_step_button(row, seat_index, "+", 1);
        });
}

fn spawn_step_button(
    parent: &mut ChildSpawnerCommands,
    seat_index: usize,
    label: &str,
    delta: i32,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(36.0),
                height: Val::Px(36.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Theme::CRIMSON),
            BorderColor::all(Theme::CARBON),
        ))
        .observe(
            move |_: On<PointerClick>,
                  mut tallies: ResMut<PlayerTallies>,
                  mut labels: Query<(&TallyValue, &mut Text)>| {
                let Some(count) = tallies.0.get_mut(seat_index) else {
                    return;
                };
                *count = if delta < 0 {
                    count.saturating_sub(delta.unsigned_abs())
                } else {
                    count.saturating_add(delta as u32)
                };
                let updated = *count;

                for (marker, mut text) in &mut labels {
                    if marker.0 == seat_index {
                        text.0 = format!("[ {updated} ]");
                    }
                }
            },
        )
        .with_child((
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(Theme::NEWSPRINT),
            Pickable::IGNORE,
        ));
}

pub(super) fn cleanup_player_tallies(mut commands: Commands) {
    commands.remove_resource::<PlayerTallies>();
}
