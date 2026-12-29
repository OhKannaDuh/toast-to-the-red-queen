use bevy::app::PluginGroup;

pub mod app;
pub mod loading;
pub mod main_menu;
pub mod round;

pub struct StatePlugins;
impl PluginGroup for StatePlugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        bevy::app::PluginGroupBuilder::start::<Self>()
            .add(app::AppStatePlugin)
            .add(loading::LoadingStatePlugin)
            .add(round::RoundStatePlugin)
            .add(main_menu::MainMenuStatePlugin)
    }
}
