use bevy::{
    app::{App, Plugin},
    audio::{GlobalVolume, Volume},
    ecs::{
        change_detection::DetectChangesMut,
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Res, ResMut},
    },
};
use serde::{Deserialize, Serialize};

use crate::app::{
    config::AppConfig,
    ext::{AppSystemsExt, SystemConditionExt},
};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Resource)]
#[serde(default, deny_unknown_fields)]
pub struct AudioConfig {
    #[serde(default)]
    master_volume: f32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self { master_volume: 1.0 }
    }
}

impl From<AudioConfig> for GlobalVolume {
    fn from(config: AudioConfig) -> Self {
        let master_volume = config.master_volume.clamp(0.0, 1.0);

        GlobalVolume {
            volume: Volume::Linear(master_volume),
        }
    }
}

impl AudioConfig {
    pub fn get_master_volume(&self) -> f32 {
        self.master_volume.clamp(0.0, 1.0)
    }

    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume = volume.clamp(0.0, 1.0);
    }
}

impl Plugin for AudioConfig {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.clone());

        app.insert_resource(GlobalVolume::from(self.clone()));

        app.on_update(
            (
                sync_audio_to_config.if_only_resource_changed::<AudioConfig, AppConfig>(),
                sync_config_to_audio.if_only_resource_changed::<AppConfig, AudioConfig>(),
                update_global_volume.if_resource_changed::<AudioConfig>(),
            )
                .chain(),
        );
    }
}

fn sync_audio_to_config(config: ResMut<AppConfig>, audio: Res<AudioConfig>) {
    config
        .map_unchanged(|c| &mut c.audio)
        .set_if_neq(audio.clone());
}

fn sync_config_to_audio(config: Res<AppConfig>, mut audio: ResMut<AudioConfig>) {
    audio.set_if_neq(config.audio.clone());
}

fn update_global_volume(mut global_volume: ResMut<GlobalVolume>, audio: Res<AudioConfig>) {
    *global_volume = GlobalVolume::from(audio.clone());
}
