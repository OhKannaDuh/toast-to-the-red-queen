use bevy::{
    app::{App, Plugin},
    asset::Assets,
    color::Color,
    ecs::{
        component::Component,
        entity::Entity,
        hierarchy::ChildSpawnerCommands,
        message::{MessageReader, MessageWriter},
        observer::On,
        query::With,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    image::Image,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    picking::{Pickable, events::PointerClick, pointer::PointerButton},
    state::state_scoped::DespawnOnExit,
    text::{FontSize, TextColor, TextFont},
    time::Time,
    ui::{
        AlignItems, BackgroundColor, BorderColor, FlexDirection, JustifyContent, Node,
        PositionType, UiRect, Val, ZIndex,
        widget::{ImageNode, Text},
    },
    ui_widgets::Button,
    utils::default,
};
use dawns_states::StateTransition;

use crate::app::{
    data::{
        lobby::{LOBBY_CODES, LobbyInfo, PlayerNames, Seat, random_lobby_code},
        round::{CurrentRound, RoundSeed},
    },
    ext::StringExt,
    i18n::{GenericI18N, scopes::CreateLobbyI18N},
    menu::create_lobby::qr_code::{QrOverlay, build_join_url, build_qr_image},
    persistance::SaveSession,
    states::{
        app::AppState,
        main_menu::{MainMenuState, MainMenuStateAppExt},
    },
    theme::{Theme, UiSpawnerExt},
};

pub mod qr_code;

#[derive(Resource)]
pub struct LobbyDraft {
    room_code: String,
    players: Vec<String>,
    starting_round: u32,
    focused_player: Option<usize>,
    seed_cursor: u64,
}

impl Default for LobbyDraft {
    fn default() -> Self {
        Self {
            room_code: random_lobby_code(),
            players: vec!["".to_string(); 3],
            starting_round: 1,
            focused_player: Some(0),
            seed_cursor: 0x517c_c1b7_2722_0a95,
        }
    }
}

#[derive(Component)]
struct CreateLobbyRoot;

pub struct CreateLobbyPlugin;
impl Plugin for CreateLobbyPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_main_menu_create_lobby(enter_create_lobby)
            .on_update_main_menu_create_lobby(handle_name_typing)
            .on_exit_main_menu_create_lobby(exit_create_lobby);
    }
}

fn enter_create_lobby(mut commands: Commands, time: Res<Time>, t: CreateLobbyI18N, g: GenericI18N) {
    let mut draft = LobbyDraft::default();
    let initial_seed = time.elapsed_secs_f64().to_bits() ^ draft.seed_cursor;
    draft.seed_cursor = initial_seed;
    draft.room_code = pick_seed(&mut draft.seed_cursor);

    rebuild_create_lobby_ui(&mut commands, &draft, &[], t, g);
    commands.insert_resource(draft);
}

fn exit_create_lobby(mut commands: Commands) {
    commands.remove_resource::<LobbyDraft>();
}

fn pick_seed(cursor: &mut u64) -> String {
    let mut rng = RoundSeed::from_seed_parts("lobby", LOBBY_CODES.len(), *cursor as u32);
    *cursor = rng.next_u64();
    let idx = (*cursor as usize) % LOBBY_CODES.len();
    LOBBY_CODES[idx].to_string()
}

fn handle_name_typing(
    mut commands: Commands,
    mut events: MessageReader<KeyboardInput>,
    mut draft: ResMut<LobbyDraft>,
    roots: Query<Entity, With<CreateLobbyRoot>>,
    t: CreateLobbyI18N,
    g: GenericI18N,
) {
    let Some(index) = draft.focused_player else {
        events.clear();
        return;
    };
    let Some(name) = draft.players.get_mut(index) else {
        events.clear();
        return;
    };

    let mut changed = false;

    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        match &event.logical_key {
            Key::Backspace => {
                changed |= name.pop().is_some();
            }
            Key::Space => {
                if name.len() < 18 {
                    name.push(' ');
                    changed = true;
                }
            }
            Key::Character(text) => {
                for ch in text.chars() {
                    if ch != ',' && !ch.is_control() && name.len() < 18 {
                        name.push(ch);
                        changed = true;
                    }
                }
            }
            _ => {}
        }
    }

    if changed {
        let existing: Vec<Entity> = roots.iter().collect();
        rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
    }
}

fn rebuild_create_lobby_ui(
    commands: &mut Commands,
    draft: &LobbyDraft,
    existing: &[Entity],
    t: CreateLobbyI18N,
    g: GenericI18N,
) {
    for &entity in existing {
        commands.entity(entity).despawn();
    }

    commands
        .spawn((
            CreateLobbyRoot,
            DespawnOnExit(MainMenuState::CreateLobby),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(20.0), Val::Px(24.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.text(&t.header_label().upper());

            // Non-editable random room code + reroll button
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(340.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Theme::CARBON),
                BorderColor::all(Theme::NEWSPRINT),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.text(&g.room_code_label(&draft.room_code).upper());

                spawn_action_button(
                    row,
                    &t.reroll_button_label().upper(),
                    Theme::CARBON,
                    Theme::NEWSPRINT,
                )
                .observe(
                    |click: On<PointerClick>,
                     mut commands: Commands,
                     mut draft: ResMut<LobbyDraft>,
                     roots: Query<Entity, With<CreateLobbyRoot>>,
                     t: CreateLobbyI18N,
                     g: GenericI18N| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        let next = pick_seed(&mut draft.seed_cursor);
                        draft.room_code = next;
                        let existing: Vec<Entity> = roots.iter().collect();
                        rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
                    },
                );
            });

            root.text(&t.players_label().upper());

            for (index, player) in draft.players.iter().enumerate() {
                let is_focused = draft.focused_player == Some(index);
                let border_color = if is_focused {
                    Theme::CRIMSON
                } else {
                    Theme::NEWSPRINT
                };
                let display = if player.is_empty() {
                    &t.no_name_placeholder_label()
                } else {
                    player.as_str()
                };

                root.spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(340.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Theme::CARBON),
                    BorderColor::all(border_color),
                ))
                .observe(
                    move |click: On<PointerClick>,
                          mut commands: Commands,
                          mut draft: ResMut<LobbyDraft>,
                          roots: Query<Entity, With<CreateLobbyRoot>>,
                          t: CreateLobbyI18N,
                          g: GenericI18N| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        draft.focused_player = Some(index);
                        let existing: Vec<Entity> = roots.iter().collect();
                        rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
                    },
                )
                .with_children(|row| {
                    row.text(display);
                    if draft.players.len() > 3 {
                        spawn_action_button(row, "X", Theme::CRIMSON, Theme::CARBON).observe(
                            move |mut click: On<PointerClick>,
                                  mut commands: Commands,
                                  mut draft: ResMut<LobbyDraft>,
                                  roots: Query<Entity, With<CreateLobbyRoot>>,
                                  t: CreateLobbyI18N,
                                  g: GenericI18N| {
                                if click.button != PointerButton::Primary {
                                    return;
                                }
                                click.propagate(false);
                                if index < draft.players.len() && draft.players.len() > 3 {
                                    draft.players.remove(index);
                                    draft.focused_player = draft
                                        .focused_player
                                        .map(|f| f.min(draft.players.len() - 1));
                                    let existing: Vec<Entity> = roots.iter().collect();
                                    rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
                                }
                            },
                        );
                    }
                });
            }

            if draft.players.len() < 7 {
                spawn_action_button(
                    root,
                    &t.add_player_button_label().upper(),
                    Theme::CARBON,
                    Theme::NEWSPRINT,
                )
                .observe(
                    |click: On<PointerClick>,
                     mut commands: Commands,
                     mut draft: ResMut<LobbyDraft>,
                     t: CreateLobbyI18N,
                     g: GenericI18N,
                     roots: Query<Entity, With<CreateLobbyRoot>>| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        if draft.players.len() < 7 {
                            draft.players.push(String::new());
                            draft.focused_player = Some(draft.players.len() - 1);
                            let existing: Vec<Entity> = roots.iter().collect();
                            rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
                        }
                    },
                );
            }

            // Starting Round stepper (1-based display, stored 0-based in CurrentRound)
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.text(&t.starting_round_label(draft.starting_round).title());

                spawn_action_button(row, "-", Theme::CARBON, Theme::NEWSPRINT).observe(
                    |click: On<PointerClick>,
                     mut commands: Commands,
                     mut draft: ResMut<LobbyDraft>,
                     roots: Query<Entity, With<CreateLobbyRoot>>,
                     g: GenericI18N,
                     t: CreateLobbyI18N| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        draft.starting_round = draft.starting_round.saturating_sub(1).max(1);
                        let existing: Vec<Entity> = roots.iter().collect();
                        rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
                    },
                );
                spawn_action_button(row, "+", Theme::CARBON, Theme::NEWSPRINT).observe(
                    |click: On<PointerClick>,
                     mut commands: Commands,
                     mut draft: ResMut<LobbyDraft>,
                     roots: Query<Entity, With<CreateLobbyRoot>>,
                     t: CreateLobbyI18N,
                     g: GenericI18N| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        draft.starting_round = draft.starting_round.saturating_add(1);
                        let existing: Vec<Entity> = roots.iter().collect();
                        rebuild_create_lobby_ui(&mut commands, &draft, &existing, t, g);
                    },
                );
            });

            // Commit lobby resources and enter AppState::InGame
            spawn_action_button(
                root,
                &t.start_game_button_label().upper(),
                Theme::CRIMSON,
                Theme::CARBON,
            )
            .observe(
                |click: On<PointerClick>,
                 mut commands: Commands,
                 draft: Res<LobbyDraft>,
                 mut app_state: StateTransition<AppState>,
                 mut messages: MessageWriter<SaveSession>| {
                    if click.button != PointerButton::Primary {
                        return;
                    }
                    let names: Vec<String> = draft
                        .players
                        .iter()
                        .enumerate()
                        .map(|(i, n)| {
                            let trimmed = n.trim();
                            if trimmed.is_empty() {
                                format!("Player {}", i + 1)
                            } else {
                                trimmed.to_owned()
                            }
                        })
                        .collect();

                    let seat_index = draft.focused_player.unwrap_or(0).min(names.len() - 1);
                    commands.insert_resource(Seat::new(seat_index));

                    commands.insert_resource(LobbyInfo::new(draft.room_code.clone(), names.len()));
                    commands.insert_resource(PlayerNames::new(names));
                    commands.insert_resource(CurrentRound(draft.starting_round - 1));

                    messages.write(SaveSession::Clear);

                    app_state.set(AppState::InGame);
                },
            );

            spawn_action_button(
                root,
                &t.qr_show_button_label().upper(),
                Theme::CARBON,
                Theme::NEWSPRINT,
            )
            .observe(
                |click: On<PointerClick>,
                 mut commands: Commands,
                 draft: Res<LobbyDraft>,
                 mut images: ResMut<Assets<Image>>,
                 existing_overlays: Query<Entity, With<QrOverlay>>,
                 t: CreateLobbyI18N,
                 g: GenericI18N| {
                    if click.button != PointerButton::Primary {
                        return;
                    }
                    for entity in &existing_overlays {
                        commands.entity(entity).despawn();
                    }

                    let url = build_join_url(&draft);
                    bevy::log::info!("Lobby QR URL: {url}");
                    let qr_handle = images.add(build_qr_image(&url, 8));

                    commands
                        .spawn((
                            QrOverlay,
                            DespawnOnExit(MainMenuState::CreateLobby),
                            Node {
                                position_type: PositionType::Absolute,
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
                            ZIndex(80),
                        ))
                        .with_children(|overlay| {
                            overlay.text(&g.room_code_label(&draft.room_code).upper());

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

                            overlay.text(&t.qr_instructions_label());

                            spawn_action_button(
                            overlay,
                            &g.close_button_label().upper(),
                            Theme::CRIMSON,
                            Theme::CARBON,
                        )
                        .observe(
                            |close: On<PointerClick>,
                            mut commands: Commands,
                            overlays: Query<Entity, With<QrOverlay>>| {
                                if close.button != PointerButton::Primary {
                                    return;
                                }
                                for entity in &overlays {
                                    commands.entity(entity).despawn();
                                }
                            },
                        );
                        });
                },
            );
        });
}

fn spawn_action_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    label: &str,
    bg: Color,
    border: Color,
) -> bevy::ecs::system::EntityCommands<'a> {
    let mut entity = parent.spawn((
        Button,
        Node {
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            border: UiRect::all(Val::Px(2.0)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    ));
    entity.with_child((
        Text::new(label),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Theme::NEWSPRINT),
        Pickable::IGNORE,
    ));
    entity
}
