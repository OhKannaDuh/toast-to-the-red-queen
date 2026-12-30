use std::f32::consts::FRAC_PI_2;

use bevy::{
    app::{App, Plugin},
    ecs::{
        component::Component,
        observer::On,
        system::{Commands, Query, Res},
    },
    picking::{Pickable, events::PointerClick, pointer::PointerButton},
    state::state_scoped::DespawnOnExit,
    text::{FontSize, Justify, TextColor, TextFont, TextLayout},
    time::Time,
    ui::{
        AlignItems, BackgroundColor, BorderColor, FlexDirection, JustifyContent, Node,
        PositionType, UiRect, UiTransform, Val, ZIndex, widget::ImageNode,
    },
    ui_widgets::Button,
    utils::default,
};
use dawns_states::StateTransition;

use crate::app::{
    data::{
        operation::OperationAssets,
        protocol::ProtocolAssets,
        role::{Role, RoleAssets},
        round::{PendingRestore, RoundSeed},
    },
    ext::StringExt,
    i18n::{GenericI18N, scopes::MainMenuI18N},
    persistance::SavedSession,
    states::{
        app::AppState,
        main_menu::{MainMenuState, MainMenuStateAppExt},
    },
    theme::Theme,
};

#[derive(Clone, Copy)]
enum MenuDeck {
    Operation,
    Role,
    Protocol,
}

#[derive(Component)]
struct MenuCard {
    deck: MenuDeck,
    face_up: bool,
    base_x: f32,
    base_y: f32,
    base_rot: f32,
    phase: f32,
}

pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_main_menu_main_menu(spawn_main_menu);
        app.on_update_main_menu_main_menu(animate_menu_cards);
    }
}

fn spawn_main_menu(
    mut commands: Commands,
    role_assets: Res<RoleAssets>,
    operation_assets: Res<OperationAssets>,
    protocol_assets: Res<ProtocolAssets>,
    saved_session: Option<Res<SavedSession>>,
    t: MainMenuI18N,
    g: GenericI18N,
) {
    commands
        .spawn((
            DespawnOnExit(MainMenuState::MainMenu),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(18.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|outer| {
            outer
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(28.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BorderColor::all(Theme::NEWSPRINT),
                    Pickable::IGNORE,
                ))
                .with_children(|frame| {
                    frame.spawn((
                        t.header_label().upper().text(),
                        TextFont {
                            font_size: FontSize::Px(11.0),
                            ..default()
                        },
                        TextColor(Theme::CRIMSON),
                        Pickable::IGNORE,
                    ));

                    frame
                        .spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(18.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|center| {
                            center
                                .spawn((
                                    Node {
                                        width: Val::Px(220.0),
                                        height: Val::Px(165.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        margin: UiRect::bottom(Val::Px(8.0)),
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ))
                                .with_children(|fan| {
                                    fan.spawn((
                                        MenuCard {
                                            deck: MenuDeck::Operation,
                                            face_up: false,
                                            base_x: -44.0,
                                            base_y: 8.0,
                                            base_rot: -0.26,
                                            phase: 0.0,
                                        },
                                        ImageNode::new(operation_assets.back().clone()),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            width: Val::Px(96.0),
                                            aspect_ratio: Some(63.5 / 88.9),
                                            ..default()
                                        },
                                        ZIndex(1),
                                    ))
                                    .observe(flip_menu_card);

                                    fan.spawn((
                                        MenuCard {
                                            deck: MenuDeck::Role,
                                            face_up: false,
                                            base_x: 0.0,
                                            base_y: -4.0,
                                            base_rot: 0.0,
                                            phase: FRAC_PI_2,
                                        },
                                        ImageNode::new(role_assets.back().clone()),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            width: Val::Px(104.0),
                                            aspect_ratio: Some(63.5 / 88.9),
                                            ..default()
                                        },
                                        ZIndex(2),
                                    ))
                                    .observe(flip_menu_card);

                                    fan.spawn((
                                        MenuCard {
                                            deck: MenuDeck::Protocol,
                                            face_up: false,
                                            base_x: 46.0,
                                            base_y: 12.0,
                                            base_rot: 0.28,
                                            phase: FRAC_PI_2 * 2.0,
                                        },
                                        ImageNode::new(protocol_assets.back().clone()),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            width: Val::Px(82.0),
                                            aspect_ratio: Some(50.0 / 75.0),
                                            ..default()
                                        },
                                        ZIndex(3),
                                    ))
                                    .observe(flip_menu_card);
                                });

                            center.spawn((
                                g.the_bureau_name().text(),
                                TextFont {
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(Theme::CRIMSON),
                                Pickable::IGNORE,
                            ));

                            center.spawn((
                                t.line_1_label().upper().text(),
                                TextFont {
                                    font_size: FontSize::Px(34.0),
                                    ..default()
                                },
                                TextColor(Theme::NEWSPRINT),
                                TextLayout::justify(Justify::Center),
                                Pickable::IGNORE,
                            ));

                            center.spawn((
                                t.line_2_label().upper().text(),
                                TextFont {
                                    font_size: FontSize::Px(34.0),
                                    ..default()
                                },
                                TextColor(Theme::NEWSPRINT),
                                TextLayout::justify(Justify::Center),
                                Pickable::IGNORE,
                            ));

                            center.spawn((
                                Node {
                                    width: Val::Px(120.0),
                                    height: Val::Px(2.0),
                                    ..default()
                                },
                                BackgroundColor(Theme::CRIMSON),
                                Pickable::IGNORE,
                            ));

                            center
                                .spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::axes(Val::Px(32.0), Val::Px(14.0)),
                                        border: UiRect::all(Val::Px(3.0)),
                                        margin: UiRect::top(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Theme::CRIMSON),
                                    BorderColor::all(Theme::CARBON),
                                ))
                                .observe(
                                    |click: On<PointerClick>,
                                     mut state: StateTransition<MainMenuState>| {
                                        if click.button == PointerButton::Primary {
                                            state.set(MainMenuState::CreateLobby);
                                        }
                                    },
                                )
                                .with_child((
                                    t.create_lobby_button_label().upper().text(),
                                    TextFont {
                                        font_size: FontSize::Px(22.0),
                                        ..default()
                                    },
                                    TextColor(Theme::NEWSPRINT),
                                    Pickable::IGNORE,
                                ));

                            if let Some(session) = saved_session {
                                center
                                    .spawn((
                                        Button,
                                        Node {
                                            flex_direction: FlexDirection::Column,
                                            align_items: AlignItems::Center,
                                            row_gap: Val::Px(2.0),
                                            padding: UiRect::axes(Val::Px(22.0), Val::Px(10.0)),
                                            border: UiRect::all(Val::Px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Theme::CARBON),
                                        BorderColor::all(Theme::NEWSPRINT),
                                    ))
                                    .observe(on_load_click)
                                    .with_child((
                                        t.resume_button_label().upper().text(),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Theme::NEWSPRINT),
                                        Pickable::IGNORE,
                                    ))
                                    .with_child((
                                        t.resume_button_round(session.round + 1).upper().text(),
                                        TextFont {
                                            font_size: FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Theme::NEWSPRINT),
                                        Pickable::IGNORE,
                                    ));
                            }
                        });

                    frame.spawn((
                        t.footer_label().upper().text(),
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

fn flip_menu_card(
    click: On<PointerClick>,
    time: Res<Time>,
    role_assets: Res<RoleAssets>,
    operation_assets: Res<OperationAssets>,
    protocol_assets: Res<ProtocolAssets>,
    mut cards: Query<(&mut MenuCard, &mut ImageNode)>,
) {
    if click.button != PointerButton::Primary {
        return;
    }

    let Ok((mut card, mut image)) = cards.get_mut(click.entity) else {
        return;
    };

    card.face_up = !card.face_up;

    let mut rng =
        RoundSeed::from_seed_parts("menu-flip", 1, time.elapsed_secs_f64().to_bits() as u32);

    image.image = match (card.deck, card.face_up) {
        (MenuDeck::Operation, false) => operation_assets.back().clone(),
        (MenuDeck::Operation, true) => operation_assets
            .draw(rng)
            .map(|(_, handle)| handle.clone())
            .unwrap_or_else(|| operation_assets.back().clone()),
        (MenuDeck::Protocol, false) => protocol_assets.back().clone(),
        (MenuDeck::Protocol, true) => protocol_assets
            .draw(rng)
            .map(|(_, handle)| handle.clone())
            .unwrap_or_else(|| protocol_assets.back().clone()),
        (MenuDeck::Role, false) => role_assets.back().clone(),
        (MenuDeck::Role, true) => {
            let roles = [Role::RedQueen, Role::RedAgent, Role::Operative];
            let picked = roles[(rng.next_u64() as usize) % roles.len()];
            role_assets.front(picked).clone()
        }
    };
}

fn animate_menu_cards(time: Res<Time>, mut cards: Query<(&MenuCard, &mut UiTransform)>) {
    let t = time.elapsed_secs() * 1.4;
    for (card, mut transform) in &mut cards {
        let wave = (t + card.phase).sin();
        transform.translation = bevy::ui::Val2::px(card.base_x, card.base_y + wave * 4.0);
        transform.rotation = bevy::math::Rot2::radians(card.base_rot + wave * 0.025);
    }
}

fn on_load_click(
    click: On<PointerClick>,
    mut commands: Commands,
    saved: Option<Res<SavedSession>>,
    mut app_state: StateTransition<AppState>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Some(session) = saved else {
        return;
    };

    commands.insert_resource(PendingRestore(session.clone()));
    app_state.set(AppState::InGame);
}
