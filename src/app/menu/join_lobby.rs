use bevy::{
    app::{App, Plugin},
    ecs::{message::MessageWriter, observer::On, system::Commands},
    picking::{Pickable, events::PointerClick, pointer::PointerButton},
    state::state_scoped::DespawnOnExit,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, BorderColor, FlexDirection, JustifyContent, Node, UiRect, Val,
        widget::Text,
    },
    ui_widgets::Button,
    utils::default,
};
use dawns_states::StateTransition;

use crate::app::{
    data::{
        lobby::{LobbyInfo, PlayerNames, Seat},
        round::CurrentRound,
    },
    ext::StringExt,
    i18n::{GenericI18N, scopes::JoinLobbyI18N},
    persistance::SaveSession,
    states::{
        app::AppState,
        main_menu::{MainMenuState, MainMenuStateAppExt},
    },
    theme::{Theme, UiSpawnerExt},
};

pub struct JoinLobbyPlugin;
impl Plugin for JoinLobbyPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_main_menu_join_lobby_on_url_query(join_lobby_or_advance);
    }
}

#[derive(Debug, Clone)]
struct JoinParams {
    room_code: String,
    names: Vec<String>,
    starting_round: u32,
}

fn current_query_string() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        return web_sys::window()?.location().search().ok();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }

    String::from_utf8_lossy(&out).into_owned()
}

fn parse_join_params(search: &str) -> Option<JoinParams> {
    let query = search.strip_prefix('?').unwrap_or(search);
    let mut room_code = None;
    let mut names = Vec::new();
    let mut starting_round = 1;

    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "room" if !value.is_empty() => room_code = Some(percent_decode(value)),
            "names" => {
                names = value
                    .split(',')
                    .map(percent_decode)
                    .map(|n| n.trim().to_owned())
                    .filter(|n| !n.is_empty())
                    .collect();
            }
            "round" => {
                if let Ok(parsed) = value.parse::<u32>() {
                    starting_round = parsed.max(1);
                }
            }
            _ => {}
        }
    }

    let room_code = room_code?;
    if names.is_empty() {
        return None;
    }

    Some(JoinParams {
        room_code,
        names,
        starting_round,
    })
}

fn join_lobby_or_advance(
    mut commands: Commands,
    mut state: StateTransition<MainMenuState>,
    t: JoinLobbyI18N,
    g: GenericI18N,
) {
    let Some(params) = current_query_string().and_then(|q| parse_join_params(&q)) else {
        state.next();
        return;
    };

    commands.insert_resource(LobbyInfo::new(params.room_code.clone(), params.names.len()));
    commands.insert_resource(PlayerNames::new(params.names.clone()));
    commands.insert_resource(CurrentRound::new(params.starting_round - 1));

    commands
        .spawn((
            DespawnOnExit(MainMenuState::JoinLobbyOnUrlQuery),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                padding: UiRect::horizontal(Val::Px(24.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.text(&g.room_code_label(&params.room_code).upper());
            root.text(&&g.round_label(params.starting_round).upper());
            root.text(&t.question_label());

            for (seat_index, name) in params.names.iter().enumerate() {
                root.spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(300.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Theme::CRIMSON),
                    BorderColor::all(Theme::CARBON),
                ))
                .observe(
                    move |click: On<PointerClick>,
                          mut commands: Commands,
                          mut app_state: StateTransition<AppState>,
                          mut messages: MessageWriter<SaveSession>| {
                        if click.button != PointerButton::Primary {
                            return;
                        }
                        commands.insert_resource(Seat::new(seat_index));
                        messages.write(SaveSession::Clear);
                        app_state.set(AppState::InGame);
                    },
                )
                .with_child((
                    Text::new(name),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextColor(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ));
            }
        });
}
