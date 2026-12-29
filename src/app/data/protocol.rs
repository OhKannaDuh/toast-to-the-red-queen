use bevy::{
    app::Plugin,
    asset::{AssetServer, Handle},
    ecs::{resource::Resource, system::Res},
    image::Image,
    platform::collections::HashMap,
};
use dawns_states::StateTransition;

use crate::app::{
    data::round::RoundSeed,
    states::loading::{LoadingState, LoadingStateAppExt},
};

mod load;

#[derive(Debug, Clone, Resource)]
pub struct ProtocolAssets {
    card_back: Handle<Image>,
    cards: HashMap<String, Handle<Image>>,
}

impl ProtocolAssets {
    pub fn back(&self) -> &Handle<Image> {
        &self.card_back
    }

    pub fn advance_on_loaded(
        assets: Res<Self>,
        asset_server: Res<AssetServer>,
        mut state: StateTransition<LoadingState>,
    ) {
        if !asset_server.is_loaded(&assets.card_back) {
            return;
        }

        for handle in assets.cards.values() {
            if !asset_server.is_loaded(handle) {
                return;
            }
        }

        state.next();
    }

    pub fn draw(&self, mut seed: RoundSeed) -> Option<(&str, &Handle<Image>)> {
        if self.cards.is_empty() {
            return None;
        }

        let mut keys: Vec<&String> = self.cards.keys().collect();
        keys.sort_unstable();

        // Mix a fixed domain tag so Protocol and Operation draws stay independent
        let mut rng = RoundSeed(seed.next_u64() ^ 0x5052_4f54_4f43_4f4c);
        let index = (rng.next_u64() as usize) % keys.len();
        let key = keys[index];

        self.cards.get(key).map(|handle| (key.as_str(), handle))
    }
}

pub struct ProtocolPlugin;
impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.on_enter_loading_protocol(ProtocolAssets::load);
        app.on_update_loading_protocol(ProtocolAssets::advance_on_loaded);
    }
}
