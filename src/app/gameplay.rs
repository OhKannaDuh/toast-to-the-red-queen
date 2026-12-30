use bevy::app::{App, Plugin};
use dawns_states::TransitionableState;

use crate::app::states::round::{RoundState, RoundStateAppExt};

mod top_bar;

mod advance;
mod cleanup;
mod initialise_data;
mod operation;
mod operation_reveal;
mod red_queen_info;
mod restore_data;
mod reveal;
mod role_reveal;
mod voting;

pub use operation::RunningOperationData;

pub struct RoundFlowPlugin;
impl Plugin for RoundFlowPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(top_bar::TopBarPlugin);

        app.add_plugins(restore_data::RestoreDataPlugin);
        app.add_plugins(initialise_data::InitialiseDataPlugin);
        app.add_plugins(role_reveal::RoleRevealPlugin);
        app.add_plugins(red_queen_info::RedQueenInfoPlugin);
        app.add_plugins(operation_reveal::OperationRevealPlugin);
        app.add_plugins(operation::OperationPlugin);
        app.add_plugins(voting::VotingPlugin);
        app.add_plugins(reveal::RevealPlugin);
        app.add_plugins(cleanup::CleanupPlugin);
        app.add_plugins(advance::AdvancePlugin);

        app.on_enter_round_done(RoundState::advance);
    }
}
