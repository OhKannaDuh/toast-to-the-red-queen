use bevy::{app::App, dev_tools::states::log_transitions};
use dawns_states::sub_state;

use crate::app::states::app::{AppState, AppStateAppExt};

sub_state! {
    MainMenu(AppState = AppState::MainMenu) => {
        JoinLobbyOnUrlQuery,
        MainMenu,
        CreateLobby,
        Error,
    }

    transitions {
        JoinLobbyOnUrlQuery => MainMenu,
        MainMenu => CreateLobby,
    }

    fallback => Error
}

impl MainMenuStatePluginExt for MainMenuStatePlugin {
    fn configure(&self, app: &mut App) {
        app.on_pre_update_app_main_menu(log_transitions::<MainMenuState>);
    }
}
