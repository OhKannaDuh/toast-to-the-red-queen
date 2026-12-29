use bevy::app::PluginGroup;

pub mod create_lobby;
mod join_lobby;
mod main_menu;

pub struct MenuPlugins;
impl PluginGroup for MenuPlugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        bevy::app::PluginGroupBuilder::start::<Self>()
            .add(main_menu::MainMenuPlugin)
            .add(create_lobby::CreateLobbyPlugin)
            .add(join_lobby::JoinLobbyPlugin)
    }
}
