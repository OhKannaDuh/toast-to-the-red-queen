#[cfg(target_arch = "wasm32")]
use bevy::ecs::message::MessageWriter;
#[cfg(any(target_arch = "wasm32", feature = "dummy-session"))]
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::{
    app::{App, Plugin},
    ecs::{
        message::{Message, MessageReader},
        system::{Commands, Res},
    },
    state::state::State,
};

#[cfg(target_arch = "wasm32")]
use crate::app::states::app::AppStateAppExt;
use crate::app::{
    data::{lobby::LobbyInfo, round::RoundData},
    ext::{AppSystemsExt, SystemConditionExt},
    gameplay::RunningOperationData,
    states::{loading::LoadingStateAppExt, round::RoundState},
};
use crate::app::{
    data::{lobby::Seat, round::CurrentRound},
    states::loading::LoadingState,
};
use dawns_states::TransitionableState;
use serde::Deserialize;

mod v1;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum AnySavedSession {
    V1(v1::SavedSession),
}

pub use v1::SavedSession;

impl From<AnySavedSession> for SavedSession {
    fn from(any: AnySavedSession) -> Self {
        match any {
            AnySavedSession::V1(s) => s,
        }
    }
}

pub struct PersistencePlugin;
impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<SaveSession>();

        app.on_update(SaveSession::handle.if_on_message::<SaveSession>());

        #[cfg(any(target_arch = "wasm32", feature = "dummy-session"))]
        app.on_enter_loading_saved_session((try_load_saved_session, LoadingState::advance).chain());
        #[cfg(not(any(target_arch = "wasm32", feature = "dummy-session")))]
        app.on_enter_loading_saved_session(LoadingState::advance);

        #[cfg(target_arch = "wasm32")]
        app.on_update_app_in_game(SaveSession::save.if_state_changed::<RoundState>());
    }
}

#[cfg(target_arch = "wasm32")]
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[derive(Debug, Clone, Message)]
pub enum SaveSession {
    Save,
    Clear,
}

impl SaveSession {
    #[cfg(target_arch = "wasm32")]
    pub fn save(mut messages: MessageWriter<Self>) {
        messages.write(Self::Save);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn handle(
        mut messages: MessageReader<Self>,
        mut commands: Commands,
        lobby: Option<Res<LobbyInfo>>,
        data: Option<Res<RoundData>>,
        seat: Option<Res<Seat>>,
        round: Option<Res<CurrentRound>>,
        state: Option<Res<State<RoundState>>>,
        running_op: Option<Res<RunningOperationData>>,
    ) {
        let Some(latest) = messages.read().last() else {
            return;
        };

        match latest {
            SaveSession::Save => {
                let (Some(lobby), Some(data), Some(seat), Some(round), Some(state)) =
                    (lobby, data, seat, round, state)
                else {
                    return;
                };

                let updated_session = SavedSession {
                    schema_version: 1,
                    room_code: lobby.code.clone(),
                    seat: seat.get(),
                    round: round.get(),
                    round_state: *state.get(),
                    round_data: data.clone(),
                    running_operation_data: running_op.as_deref().cloned(),
                };

                #[cfg(target_arch = "wasm32")]
                if let (Some(storage), Ok(json)) =
                    (local_storage(), serde_json::to_string(&updated_session))
                {
                    let _ = storage.set_item(STORAGE_KEY, &json);
                }

                commands.insert_resource(updated_session);
            }
            SaveSession::Clear => {
                commands.remove_resource::<SavedSession>();

                #[cfg(target_arch = "wasm32")]
                if let Some(storage) = local_storage() {
                    let _ = storage.remove_item(STORAGE_KEY);
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "saved_session";

#[cfg(any(target_arch = "wasm32", feature = "dummy-session"))]
fn parse_saved_session(raw: &str) -> Option<SavedSession> {
    match serde_json::from_str::<AnySavedSession>(raw) {
        Ok(any) => Some(any.into()),
        Err(err) => {
            bevy::log::warn!("Failed to parse saved session: {err}");
            None
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn read_saved_session() -> Option<SavedSession> {
    let storage = local_storage()?;
    let raw = storage.get_item(STORAGE_KEY).ok()??;
    let parsed = parse_saved_session(&raw);
    if parsed.is_none() {
        let _ = storage.remove_item(STORAGE_KEY);
    }
    parsed
}

#[cfg(all(not(target_arch = "wasm32"), feature = "dummy-session"))]
fn read_saved_session() -> Option<SavedSession> {
    const DUMMY_PATH: &str = "dev/dummy_session.json";
    let raw = std::fs::read_to_string(DUMMY_PATH)
        .inspect_err(|err| bevy::log::warn!("Could not read {DUMMY_PATH}: {err}"))
        .ok()?;
    parse_saved_session(&raw)
}

#[cfg(any(target_arch = "wasm32", feature = "dummy-session"))]
fn try_load_saved_session(mut commands: Commands) {
    bevy::log::info!("Attempting to load saved session");
    if let Some(session) = read_saved_session() {
        bevy::log::info!("Loaded saved session: {session:?}");
        commands.insert_resource(session);
    } else {
        bevy::log::info!("No saved session found");
    }
}
