use bevy::{
    ecs::{
        component::Component,
        hierarchy::ChildSpawnerCommands,
        observer::On,
        query::With,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    picking::{Pickable, events::PointerClick},
    text::{FontSize, TextColor, TextFont},
    time::Time,
    ui::{
        AlignItems, BackgroundColor, BorderColor, FlexDirection, JustifyContent, Node, UiRect, Val,
        widget::Text,
    },
    ui_widgets::Button,
    utils::default,
};
use bevy_intl::I18n;
use dawns_states::TransitionableState;

use crate::app::{
    i18n::scopes::OperationTimerI18N,
    states::round::RoundState,
    theme::{Theme, UiSpawnerExt},
};

const OPERATION_DURATION_SECS: f32 = 5.0 * 60.0;

#[derive(Resource)]
pub(super) struct OperationTimer {
    remaining_secs: f32,
    running: bool,
}

impl Default for OperationTimer {
    fn default() -> Self {
        Self {
            remaining_secs: OPERATION_DURATION_SECS,
            running: true,
        }
    }
}

#[derive(Component)]
pub struct TimerText;

#[derive(Component)]
pub struct PauseLabel;

pub(super) fn spawn_timer_section(
    parent: &mut ChildSpawnerCommands,
    is_director: bool,
    t: OperationTimerI18N,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                padding: UiRect::bottom(Val::Px(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            if is_director {
                root.text(&t.tu("label"));

                root.spawn((
                    TimerText,
                    Text::new(format_mm_ss(OPERATION_DURATION_SECS)),
                    TextFont {
                        font_size: FontSize::Px(54.0),
                        ..default()
                    },
                    TextColor(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ));
            }

            root.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|buttons| {
                if is_director {
                    buttons
                        .spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Theme::CARBON),
                            BorderColor::all(Theme::NEWSPRINT),
                        ))
                        .observe(
                            |_: On<PointerClick>,
                            mut timer: ResMut<OperationTimer>,
                            t: OperationTimerI18N,
                            mut label: Query<&mut Text, With<PauseLabel>>| {
                                timer.running = !timer.running;
                                if let Ok(mut text) = label.single_mut() {
                                    let key = if timer.running {
                                        "pause.label"
                                    } else {
                                        "resume.label"
                                    };
                                    text.0 = t.tu(key);
                                }
                            },
                        )

                        .with_child((
                            PauseLabel,
                            Text::new(t.tu("pause.label")),
                            TextFont {
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Theme::NEWSPRINT),
                            Pickable::IGNORE,
                        ));
                }

                buttons
                    .spawn((
                        Button,
                        Node {
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Theme::CRIMSON),
                        BorderColor::all(Theme::CARBON),
                    ))
                    .observe(RoundState::advance_on_click)
                    .with_child((
                        Text::new(t.tu("end.label")),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Theme::NEWSPRINT),
                        Pickable::IGNORE,
                    ));
            });
        });
}

pub(super) fn tick_director_timer(
    time: Res<Time>,
    timer: Option<ResMut<OperationTimer>>,
    mut query: Query<(&mut Text, &mut TextColor), With<TimerText>>,
) {
    let Some(mut timer) = timer else {
        return;
    };

    if timer.running && timer.remaining_secs > 0.0 {
        timer.remaining_secs = (timer.remaining_secs - time.delta_secs()).max(0.0);
    }

    if let Ok((mut text, mut color)) = query.single_mut() {
        text.0 = format_mm_ss(timer.remaining_secs);
        color.0 = if timer.remaining_secs <= 30.0 {
            Theme::CRIMSON
        } else {
            Theme::NEWSPRINT
        };
    }
}

pub(super) fn cleanup_director_timer(mut commands: Commands) {
    commands.remove_resource::<OperationTimer>();
}

fn format_mm_ss(secs: f32) -> String {
    let total = secs.ceil() as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}
