use bevy::ecs::resource::Resource;
use serde::{Deserialize, Serialize};

use crate::app::{
    data::round::RoundData, gameplay::RunningOperationData, states::round::RoundState,
};

#[derive(Serialize, Deserialize, Debug, Clone, Resource)]
#[serde(deny_unknown_fields)]
pub struct SavedSession {
    pub schema_version: u32,
    pub room_code: String,
    pub seat: usize,
    pub round: u32,
    pub round_state: RoundState,
    pub round_data: RoundData,
    pub running_operation_data: Option<RunningOperationData>,
}
