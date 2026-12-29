use std::num::NonZero;

use bevy::window::{
    PresentMode, WindowLevel, WindowMode, WindowPlugin, WindowPosition, WindowResolution,
    WindowTheme,
};
use serde::{Deserialize, Serialize};

use crate::app::Game;

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default, deny_unknown_fields)]
pub struct WindowConfig {
    pub present_mode: Option<PresentMode>,
    pub mode: Option<WindowMode>,
    pub position: Option<WindowPosition>,
    pub resolution: Option<WindowResolution>,
    pub resizable: Option<bool>,
    pub decorations: Option<bool>,
    pub desired_maximum_frame_latency: Option<NonZero<u32>>,
    pub window_theme: Option<WindowTheme>,
    pub window_level: Option<WindowLevel>,
}

impl WindowConfig {
    pub fn is_blank(&self) -> bool {
        self.present_mode.is_none()
            && self.mode.is_none()
            && self.position.is_none()
            && self.resolution.is_none()
            && self.resizable.is_none()
            && self.decorations.is_none()
            && self.desired_maximum_frame_latency.is_none()
            && self.window_theme.is_none()
            && self.window_level.is_none()
    }
}

impl From<WindowConfig> for WindowPlugin {
    fn from(config: WindowConfig) -> Self {
        let mut window = Game::window();

        if let Some(present_mode) = config.present_mode {
            window.present_mode = present_mode;
        }
        if let Some(mode) = config.mode {
            window.mode = mode;
        }
        if let Some(position) = config.position {
            window.position = position;
        }
        if let Some(resolution) = config.resolution {
            window.resolution = resolution;
        }
        if let Some(resizable) = config.resizable {
            window.resizable = resizable;
        }
        if let Some(decorations) = config.decorations {
            window.decorations = decorations;
        }
        if let Some(latency) = config.desired_maximum_frame_latency {
            window.desired_maximum_frame_latency = Some(latency);
        }
        if let Some(theme) = config.window_theme {
            window.window_theme = Some(theme);
        }
        if let Some(level) = config.window_level {
            window.window_level = level;
        }

        WindowPlugin {
            primary_window: Some(window),
            ..Default::default()
        }
    }
}
