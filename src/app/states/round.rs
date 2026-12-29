use dawns_states::sub_state;

use bevy::{app::App, dev_tools::states::log_transitions};

use crate::app::states::app::{AppState, AppStateAppExt};

sub_state! {
    Round(AppState = AppState::InGame) => {
        InitialiseData,
        RoleReveal,
        RedQueenInfo,
        OperationReveal,
        Operation,
        Voting,
        Reveal,
        Cleanup,
        Advance,
        Done,
        Error,
    }

    transitions {
        InitialiseData => RoleReveal,
        RoleReveal => RedQueenInfo,
        RedQueenInfo => OperationReveal,
        OperationReveal => Operation,
        Operation => Voting,
        Voting => Reveal,
        Reveal => Cleanup,
        Cleanup => Advance,
        Advance => Done,
        Done => InitialiseData,
    }

    fallback => Error
}

impl RoundStatePluginExt for RoundStatePlugin {
    fn configure(&self, app: &mut App) {
        app.on_pre_update_app_in_game(log_transitions::<RoundState>);
    }
}
