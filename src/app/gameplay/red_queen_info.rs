use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};
use bevy_intl::i18n_args;

use crate::app::{
    data::round::RoundData,
    i18n::scopes::RedQueenInfoI18N,
    states::round::{RoundState, RoundStateAppExt},
    theme::{ThemeUiCommandsExt, UiSpawnerExt},
    ui::UiSlots,
};

pub struct RedQueenInfoPlugin;
impl Plugin for RedQueenInfoPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_red_queen_info(reveal_red_queen_info);
    }
}

fn reveal_red_queen_info(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    t: RedQueenInfoI18N,
) {
    commands
        .ui_body(&slots, RoundState::RedQueenInfo)
        .with_children(|root| {
            root.protocol_card(data.protocol_image.clone());

            if data.is_red_queen() {
                let label = t.t_with_plural_args(
                    "red_agent.label",
                    data.red_agents_count(),
                    i18n_args! {
                        red_agent_names = data.red_agents_label()
                    },
                );
                root.text(&label);
                root.text(&t.t("red_queen.instructions.label"));
            } else {
                root.text(&t.t("other.instructions_1.label"));
                root.text(&t.t("other.instructions_2.label"));
            }

            root.bottom_button(&t.tu("next_button.label"));
        });
}
