use dawns_states::sub_state;

use bevy::{app::App, dev_tools::states::log_transitions};

use crate::app::{ext::AppSystemsExt, states::app::AppState};

sub_state! {
    Round(AppState = AppState::InGame) => {
        RestoreData,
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
        RestoreData => InitialiseData,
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
        #[cfg(debug_assertions)]
        app.on_pre_update(log_transitions::<RoundState>);
    }
}
