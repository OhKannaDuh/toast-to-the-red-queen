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
    i18n::scopes::{ClearanceI18N, RevealI18N},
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
    clearance: ClearanceI18N,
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
                list.text(&format!(
                    "{}: {}",
                    clearance.t("red_queen.name"),
                    data.red_queen_name
                ));

                if !data.red_agent_names.is_empty() {
                    let label =
                        clearance.t_with_plural("red_agent.name", data.red_agent_names.len());

                    list.text(&format!("{label}: {}", data.red_agent_names.join(", ")));
                }

                if !data.operative_names.is_empty() {
                    let label =
                        clearance.t_with_plural("operative.name", data.operative_names.len());
                    list.text(&format!("{label}: {}", data.operative_names.join(", ")));
                }
            });

            root.bottom_button(&t.tu("next_button.label"));
        });
}
