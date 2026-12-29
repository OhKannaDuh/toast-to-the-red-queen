use bevy::{
    app::{App, Plugin},
    asset::Assets,
    ecs::{
        component::Component,
        entity::Entity,
        hierarchy::ChildOf,
        observer::On,
        query::{With, Without},
        system::{Commands, Query, Res, ResMut},
    },
    image::Image,
    picking::{Pickable, events::PointerClick, pointer::PointerButton},
    state::state_scoped::DespawnOnExit,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, BorderColor, FlexDirection, JustifyContent, Node, UiRect, Val,
        widget::{ImageNode, Text},
    },
    ui_widgets::Button,
    utils::default,
};

use crate::app::{
    data::{
        lobby::{LobbyInfo, PlayerNames},
        round::{CurrentRound, RoundData},
    },
    i18n::scopes::TopBarI18N,
    menu::create_lobby::qr_code::{build_qr_image, current_base_url, percent_encode},
    states::app::{AppState, AppStateAppExt},
    theme::{Theme, UiSpawnerExt},
    ui::UiSlots,
};

#[derive(Component)]
struct HeaderLobbyText;

#[derive(Component)]
struct HeaderRoundText;

#[derive(Component)]
struct HeaderDirectorText;

#[derive(Component)]
struct InGameQrOverlay;

pub struct TopBarPlugin;
impl Plugin for TopBarPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_app_in_game(spawn_top_bar);
        app.on_update_app_in_game(sync_top_bar);
    }
}

fn spawn_top_bar(mut commands: Commands, slots: Res<UiSlots>, t: TopBarI18N) {
    commands
        .spawn((
            ChildOf(slots.top),
            DespawnOnExit(AppState::InGame),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                border: UiRect::bottom(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Theme::CARBON),
            BorderColor::all(Theme::CRIMSON),
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            // Top row: Lobby on the left, Round on the right
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    HeaderLobbyText,
                    Text::new(format!("{}: --", t.tu("lobby_code.label"))),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ));

                row.spawn((
                    HeaderRoundText,
                    Text::new(format!("{}: --", t.tu("round.label"))),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ));
            });

            // Second row: active Director on the left, QR button on the right
            bar.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    HeaderDirectorText,
                    Text::new(format!("{}: --", t.tu("director.label"))),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Theme::CRIMSON),
                    Pickable::IGNORE,
                ));

                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(Theme::CARBON),
                    BorderColor::all(Theme::NEWSPRINT),
                ))
                .observe(open_in_game_qr)
                .with_child((
                    Text::new(format!("{}", t.tu("qr_button.label"))),
                    TextFont {
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ));
            });
        });
}

fn open_in_game_qr(
    click: On<PointerClick>,
    mut commands: Commands,
    slots: Res<UiSlots>,
    lobby: Option<Res<LobbyInfo>>,
    players: Option<Res<PlayerNames>>,
    round: Option<Res<CurrentRound>>,
    mut images: ResMut<Assets<Image>>,
    existing: Query<Entity, With<InGameQrOverlay>>,
    t: TopBarI18N,
) {
    if click.button != PointerButton::Primary {
        return;
    }

    let (Some(lobby), Some(players), Some(round)) = (lobby, players, round) else {
        return;
    };

    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let encoded_names: Vec<String> = players
        .0
        .iter()
        .map(|name| percent_encode(&name.replace(',', "")))
        .collect();

    let url = format!(
        "{}?room={}&names={}&round={}",
        current_base_url(),
        percent_encode(&lobby.code),
        encoded_names.join(","),
        round.0 + 1
    );

    let qr_handle = images.add(build_qr_image(&url, 8));

    commands
        .spawn((
            ChildOf(slots.overlay),
            InGameQrOverlay,
            DespawnOnExit(AppState::InGame),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                padding: UiRect::horizontal(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Theme::CARBON),
        ))
        .with_children(|overlay| {
            overlay.text(&format!(
                "{}: {} // {} {}",
                t.tu("lobby_code.label"),
                lobby.code,
                t.t("round.label"),
                round.0 + 1
            ));

            overlay.spawn((
                ImageNode::new(qr_handle),
                Node {
                    width: Val::Px(260.0),
                    height: Val::Px(260.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));

            overlay.text(&t.t("qr.instructions.label"));

            overlay
                .spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(24.0), Val::Px(12.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Theme::CRIMSON),
                    BorderColor::all(Theme::CARBON),
                ))
                .observe(
                    |close: On<PointerClick>,
                     mut commands: Commands,
                     overlays: Query<Entity, With<InGameQrOverlay>>| {
                        if close.button != PointerButton::Primary {
                            return;
                        }
                        for entity in &overlays {
                            commands.entity(entity).despawn();
                        }
                    },
                )
                .with_child((
                    Text::new(&t.tu("qr.close_button.label")),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ));
        });
}

fn sync_top_bar(
    lobby: Option<Res<LobbyInfo>>,
    round: Option<Res<CurrentRound>>,
    round_data: Option<Res<RoundData>>,
    mut lobby_q: Query<&mut Text, With<HeaderLobbyText>>,
    mut round_q: Query<
        &mut Text,
        (
            With<HeaderRoundText>,
            Without<HeaderLobbyText>,
            Without<HeaderDirectorText>,
        ),
    >,
    mut director_q: Query<
        &mut Text,
        (
            With<HeaderDirectorText>,
            Without<HeaderLobbyText>,
            Without<HeaderRoundText>,
        ),
    >,
    t: TopBarI18N,
) {
    if let (Some(lobby), Ok(mut text)) = (lobby, lobby_q.single_mut()) {
        let next = format!(
            "{}: {}",
            t.tu("lobby_code.label"),
            lobby.code.to_ascii_uppercase()
        );
        if text.0 != next {
            text.0 = next;
        }
    }

    if let (Some(round), Ok(mut text)) = (round, round_q.single_mut()) {
        let next = format!("{}: {}", t.tu("round.label"), round.0 + 1);
        if text.0 != next {
            text.0 = next;
        }
    }

    if let (Some(data), Ok(mut text)) = (round_data, director_q.single_mut()) {
        let next = format!(
            "{}: {}",
            t.tu("director.label"),
            data.director_name.to_ascii_uppercase()
        );
        if text.0 != next {
            text.0 = next;
        }
    }
}
