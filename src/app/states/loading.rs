use dawns_states::{TransitionableState, sub_state};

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

use crate::app::{ext::AppSystemsExt, scene::StateSceneEntitySpawner, states::app::AppState};

sub_state! {
    Loading(AppState = AppState::Loading) => {
        SavedSession,
        Role,
        Protocol,
        Operation,
        Done,
        Error,
    }

    transitions {
        SavedSession => Role,
        Role => Protocol,
        Protocol => Operation,
        Operation => Done,
    }

    fallback => Error
}

#[derive(Debug, Clone, Resource)]
pub struct LoadingStateErrorScreenContext {
    message: String,
}

pub struct LoadingStateErrorScreen;
impl StateSceneEntitySpawner for LoadingStateErrorScreen {
    type State = LoadingState;
    fn state() -> Self::State {
        LoadingState::Error
    }
}

impl LoadingStateErrorScreen {
    pub fn on_enter(mut commands: Commands, context: Option<Res<LoadingStateErrorScreenContext>>) {
        let message = context
            .as_deref()
            .map(|ctx| ctx.message.as_str())
            .unwrap_or("An error occurred while loading the application.");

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

impl LoadingStatePluginExt for LoadingStatePlugin {
    fn configure(&self, app: &mut App) {
        #[cfg(debug_assertions)]
        app.on_pre_update(log_transitions::<LoadingState>);

        app.on_enter_loading_done(AppState::advance);

        app.on_enter_loading_error(LoadingStateErrorScreen::on_enter);
    }
}
