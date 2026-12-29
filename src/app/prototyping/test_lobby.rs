use bevy::prelude::*;
use dawns_states::StateTransition;

use crate::app::{
    data::{
        lobby::{LobbyInfo, PlayerNames, Seat},
        round::CurrentRound,
    },
    states::{
        app::{AppState, AppStateAppExt},
        loading::LoadingStateAppExt,
    },
};

pub struct TestLobbyPlugin;
impl Plugin for TestLobbyPlugin {
    fn build(&self, app: &mut App) {
        // Skip main menu
        app.on_exit_loading_done(|mut state: StateTransition<AppState>| {
            state.set(AppState::InGame);
        });

        app.on_enter_app_in_game(setup_test_lobby);
    }
}

#[allow(dead_code)]
const SEAT_DAWN: usize = 0;
#[allow(dead_code)]
const SEAT_ALICE: usize = 1;
#[allow(dead_code)]
const SEAT_RUDY: usize = 2;
#[allow(dead_code)]
const SEAT_MISHA: usize = 3;

fn setup_test_lobby(mut commands: Commands) {
    commands.insert_resource(CurrentRound::default());
    commands.insert_resource(Seat::new(SEAT_DAWN));

    commands.insert_resource(LobbyInfo::new("RedQueen".to_string(), 4));

    commands.insert_resource(PlayerNames::new(vec![
        "Dawn".to_string(),
        "Alice".to_string(),
        "Rudy".to_string(),
        "Misha".to_string(),
    ]));
}
