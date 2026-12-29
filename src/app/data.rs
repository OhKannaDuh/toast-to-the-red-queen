pub mod operation;
pub mod protocol;
pub mod role;

pub mod lobby;
pub mod round;

pub struct DataPlugins;
impl bevy::app::PluginGroup for DataPlugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        bevy::app::PluginGroupBuilder::start::<Self>()
            .add(operation::OperationPlugin)
            .add(protocol::ProtocolPlugin)
            .add(role::RolePlugin)
    }
}
