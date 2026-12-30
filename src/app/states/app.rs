use dawns_states::state;

use bevy::{
    app::App,
    camera::Camera2d,
    color::Color,
    dev_tools::states::log_transitions,
    ecs::{
        hierarchy::Children,
        resource::Resource,
        system::{Commands, Res},
    },
    scene::{CommandsSceneExt, SceneList, bsn, bsn_list},
    text::{FontSize, TextColor, TextFont},
    ui::{AlignItems, BackgroundColor, JustifyContent, Node, percent, widget::Text},
};

use crate::app::{ext::AppSystemsExt, scene::StateSceneEntitySpawner};

state! {
    App => {
        Loading,
        MainMenu,
        InGame,
        Error,
    }

    transitions {
        Loading => MainMenu
    }

    fallback => Error
}

#[derive(Debug, Clone, Resource)]
pub struct AppStateErrorScreenContext {
    message: String,
}

pub struct AppStateErrorScreen;
impl StateSceneEntitySpawner for AppStateErrorScreen {
    type State = AppState;
    fn state() -> Self::State {
        AppState::Error
    }
}

impl AppStateErrorScreen {
    pub fn on_enter(mut commands: Commands, context: Option<Res<AppStateErrorScreenContext>>) {
        let message = context
            .as_deref()
            .map(|ctx| ctx.message.as_str())
            .unwrap_or("An error occurred in the application.");

        commands.spawn_scene_list(Self::scene(message));
    }

    fn scene(message: &str) -> impl SceneList {
        bsn_list! {
            @Self::spawn("Camera", bsn! {
                Camera2d
            })
            --
            @Self::spawn("UI", bsn! {
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                }
                BackgroundColor(Color::srgb(0.8, 0.1, 0.1))
                Children [
                    Text(message)
                    TextFont {
                        font_size: FontSize::Px(40.0),
                    }
                    TextColor(Color::WHITE)
                ]
            })
        }
    }
}

impl AppStatePluginExt for AppStatePlugin {
    fn configure(&self, app: &mut App) {
        #[cfg(debug_assertions)]
        app.on_pre_update(log_transitions::<AppState>);
        // Show error screen if an error occurs in the application
        app.on_enter_app_error(AppStateErrorScreen::on_enter);
    }
}
