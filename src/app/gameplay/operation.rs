use bevy::{
    app::{App, Plugin},
    ecs::{
        schedule::IntoScheduleConfigs,
        system::{Commands, Res},
    },
};

use crate::app::{
    data::round::RoundData,
    i18n::scopes::OperationTimerI18N,
    states::round::{RoundState, RoundStateAppExt},
    theme::ThemeUiCommandsExt,
    ui::UiSlots,
};

mod card_peek;
mod operation_timer;
mod player_tally;

pub struct OperationPlugin;
impl Plugin for OperationPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_operation(
            (spawn_operation_screen, card_peek::spawn_card_peek_bar).chain(),
        );
        app.on_update_round_operation(operation_timer::tick_director_timer);
        app.on_exit_round_operation((
            operation_timer::cleanup_director_timer,
            player_tally::cleanup_player_tallies,
        ));
    }
}

fn spawn_operation_screen(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    t: OperationTimerI18N,
) {
    let is_director = data.is_director();
    if is_director {
        commands.insert_resource(operation_timer::OperationTimer::default());
    }
    commands.insert_resource(player_tally::PlayerTallies::new(data.player_count()));

    commands
        .ui_body(&slots, RoundState::Operation)
        .with_children(|body| {
            operation_timer::spawn_timer_section(body, is_director, t);
            player_tally::spawn_tally_section(body, &data);
        });
}
