use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};

use crate::app::{
    data::round::RoundData,
    ext::StringExt,
    i18n::{GenericI18N, scopes::RedQueenInfoI18N},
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
    g: GenericI18N,
) {
    commands
        .ui_body(&slots, RoundState::RedQueenInfo)
        .with_children(|root| {
            root.protocol_card(data.protocol_image.clone());

            if data.is_red_queen() {
                let label = t.red_agent_label(data.red_agents_count(), data.red_agents_label());

                root.text(&label);
                // root.text(&t.t("red_queen.instructions.label"));
                root.text(&t.red_queen_instructions_label());
            } else {
                root.text(&t.other_instructions_1_label());
                root.text(&t.other_instructions_2_label());
            }

            root.bottom_button(&g.next_button_label().upper());
        });
}
