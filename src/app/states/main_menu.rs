use bevy::{app::App, dev_tools::states::log_transitions};
use dawns_states::sub_state;

use crate::app::{ext::AppSystemsExt, states::app::AppState};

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
        #[cfg(debug_assertions)]
        app.on_pre_update(log_transitions::<MainMenuState>);
    }
}
