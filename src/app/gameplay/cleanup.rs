use bevy::{
    app::{App, Plugin},
    ecs::schedule::IntoScheduleConfigs,
};
use dawns_states::TransitionableState;

use crate::app::{
    data::round::RoundData,
    states::round::{RoundState, RoundStateAppExt},
};

pub struct CleanupPlugin;
impl Plugin for CleanupPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_cleanup((RoundData::cleanup, RoundState::advance).chain());
    }
}
