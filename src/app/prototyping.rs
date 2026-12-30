use bevy::prelude::*;

#[cfg(feature = "test-lobby")]
mod test_lobby;

pub struct PrototypingPlugin;
impl Plugin for PrototypingPlugin {
    #[allow(unused_variables)]
    fn build(&self, app: &mut App) {
        #[cfg(feature = "test-lobby")]
        app.add_plugins(test_lobby::TestLobbyPlugin);
    }
}
