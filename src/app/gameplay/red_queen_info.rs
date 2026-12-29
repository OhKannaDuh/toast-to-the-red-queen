use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};

use crate::app::{
    data::round::RoundData,
    states::round::{RoundState, RoundStateAppExt},
    theme::{ThemeUiCommandsExt, UiSapwnerExt},
    ui::UiSlots,
};

pub struct RedQueenInfoPlugin;
impl Plugin for RedQueenInfoPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_red_queen_info(reveal_red_queen_info);
    }
}

fn reveal_red_queen_info(mut commands: Commands, slots: Res<UiSlots>, data: Res<RoundData>) {
    if data.is_red_queen() {
        bevy::log::info!("Your agents are: {:?}", data.red_agent_names);
    }

    commands
        .ui_body(&slots, RoundState::RedQueenInfo)
        .with_children(|root| {
            root.protocol_card(data.protocol_image.clone());

            if data.is_red_queen() {
                let label = format!("Red Agents: {}", data.red_agents_label());
                root.text(&label);
                root.text("Once you're ready, close your eyes and knock on the table.");
            } else {
                root.text("Protocol only visible to Red Queen");
                root.text("Your eyes should be closed.");
            }

            root.bottom_button("NEXT");
        });
}
