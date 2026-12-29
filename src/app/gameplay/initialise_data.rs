#[cfg(debug_assertions)]
use bevy::ecs::system::Res;
use bevy::{
    app::{App, Plugin},
    ecs::schedule::IntoScheduleConfigs,
};
use dawns_states::TransitionableState;

#[cfg(debug_assertions)]
use crate::app::data::{lobby::Seat, round::RoundSeedHelper};
use crate::app::{
    data::round::RoundData,
    states::round::{RoundState, RoundStateAppExt},
};

pub struct InitialiseDataPlugin;
impl Plugin for InitialiseDataPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_initialise_data((RoundData::build, RoundState::advance).chain());

        #[cfg(debug_assertions)]
        app.on_exit_round_initialise_data(dump_round_info);
    }
}

#[cfg(debug_assertions)]
fn dump_round_info(seed_helper: RoundSeedHelper, seat: Res<Seat>, round_data: Res<RoundData>) {
    if let Some(my_name) = round_data.name_at(seat.0) {
        bevy::log::info!("You are Player {}: {}", seat.0, my_name);
    }

    bevy::log::info!(
        "Round {}:\n\tRole {:?},\n\tSeat {},\n\tDirector {} (Seat {}),\n\tSeed {:?}",
        seed_helper.round.0,
        round_data.current_role,
        seat.0,
        round_data.director_name,
        round_data.director_seat_index,
        seed_helper.seed(),
    );

    for (player_index, (player_name, player_role)) in round_data.player_info.iter().enumerate() {
        bevy::log::info!(
            "\tPlayer {}: {} (Role: {:?})",
            player_index,
            player_name,
            player_role
        );
    }

    bevy::log::info!("\tProtocol: {:?}", round_data.protocol_key);
    bevy::log::info!("\tOperation: {:?}", round_data.operation_key);
}
