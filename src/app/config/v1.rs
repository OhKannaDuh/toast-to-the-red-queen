use bevy::{app::Plugin, ecs::resource::Resource};
use serde::{Deserialize, Serialize};

pub mod audio;
pub mod window;

use audio::AudioConfig;
use window::WindowConfig;

#[derive(Serialize, Deserialize, Debug, Clone, Resource)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default)]
    pub audio: AudioConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            window: WindowConfig::default(),
            audio: AudioConfig::default(),
        }
    }
}

impl Plugin for Config {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.insert_resource(self.clone());

        app.add_plugins(self.audio.clone());
    }
}
