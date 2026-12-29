use bevy::{
    app::{App, Plugin},
    ecs::schedule::IntoScheduleConfigs,
};
use dawns_states::TransitionableState;

use crate::app::{
    data::round::CurrentRound,
    states::round::{RoundState, RoundStateAppExt},
};

pub struct AdvancePlugin;
impl Plugin for AdvancePlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_advance((CurrentRound::advance, RoundState::advance).chain());
    }
}
