use bevy::app::{App, Plugin};

use crate::app::{data::round::PendingRestore, states::round::RoundStateAppExt};

pub struct RestoreDataPlugin;
impl Plugin for RestoreDataPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_restore_data(PendingRestore::try_restore_or_advance);
    }
}
