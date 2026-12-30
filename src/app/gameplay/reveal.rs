use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
    picking::Pickable,
    ui::prelude::*,
    utils::default,
};

use crate::app::{
    data::{
        protocol::ProtocolAssets,
        round::{RoundData, RoundSeedHelper},
    },
    ext::StringExt,
    i18n::scopes::RevealI18N,
    states::round::{RoundState, RoundStateAppExt},
    theme::{Theme, ThemeUiCommandsExt, UiSpawnerExt},
    ui::UiSlots,
};

pub struct RevealPlugin;
impl Plugin for RevealPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_reveal(spawn_reveal_ui);
    }
}

fn spawn_reveal_ui(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    seed_helper: RoundSeedHelper,
    protocol_assets: Res<ProtocolAssets>,
    t: RevealI18N,
) {
    let protocol_handle = protocol_assets
        .draw(seed_helper.seed())
        .map(|(_, handle)| handle.clone())
        .unwrap_or_else(|| protocol_assets.back().clone());

    commands
        .ui_body(&slots, RoundState::Reveal)
        .with_children(|root| {
            root.protocol_card(protocol_handle);

            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(320.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Theme::CARBON),
                BorderColor::all(Theme::NEWSPRINT),
                Pickable::IGNORE,
            ))
            .with_children(|list| {
                // list.text(&t!(t, "red_queen.label", { name => data.red_queen_name.clone() }));
                list.text(&t.red_queen_label(&data.red_queen_name));

                let red_agent_count = data.red_agents_count();
                if red_agent_count > 0 {
                    let names = data.red_agents_label();
                    list.text(&t.red_agent_label(red_agent_count, names));
                }

                let operative_count = data.operative_names.len();
                if operative_count > 0 {
                    let names = data.operative_names.join(", ");
                    list.text(&t.operative_label(operative_count, names));
                }
            });

            root.bottom_button(&t.next_button_label().upper());
        });
}
