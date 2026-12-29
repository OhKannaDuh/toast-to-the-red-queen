use bevy::{
    DefaultPlugins,
    app::{App, AppExit, PluginGroup},
    asset::{AssetMetaCheck, AssetPlugin},
    utils::default,
    window::{Window, WindowPlugin, WindowResolution},
};
use bevy_intl::{I18nConfig, I18nPlugin};
use clap::ValueEnum;
use convert_case::Casing;

use crate::app::config::{AppConfig, ConfigPlugin};

pub mod config;
pub mod data;
pub mod error_handler;
pub mod ext;
pub mod i18n;
pub mod scene;
pub mod states;
pub mod theme;
pub mod ui;

mod camera;
mod gameplay;
mod menu;

#[cfg(any(debug_assertions, feature = "debug"))]
mod prototyping;

pub struct Game;
impl Game {
    pub const APP_QUALIFIER: &'static str = "com";
    pub const APP_ORGANIZATION: &'static str = "ohkannaduh";
    pub const APP_NAME: &'static str = env!("CARGO_PKG_NAME");

    /// Get the project directories for the application.
    pub fn get_project_dirs() -> Option<directories::ProjectDirs> {
        directories::ProjectDirs::from(Self::APP_QUALIFIER, Self::APP_ORGANIZATION, Self::APP_NAME)
    }

    pub fn create_project_dirs_if_missing() -> Result<(), std::io::Error> {
        let Some(dirs) = Self::get_project_dirs() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Could not determine project directories.",
            ));
        };

        if !dirs.config_dir().exists() {
            if let Err(e) = std::fs::create_dir_all(dirs.config_dir()) {
                eprintln!("Failed to create config directory: {}", e);
                return Err(e);
            }
        }

        if !dirs.data_dir().exists() {
            if let Err(e) = std::fs::create_dir_all(dirs.data_dir()) {
                eprintln!("Failed to create data directory: {}", e);
                return Err(e);
            }
        }

        Ok(())
    }

    pub fn run(config: AppConfig, mobile_test: Option<MobileResolutionTest>) -> AppExit {
        App::new()
            .add_plugins(Plugins::new(config, mobile_test))
            .run()
    }

    pub fn window_title() -> String {
        Self::APP_NAME
            .replace("-", " ")
            .replace("_", " ")
            .to_case(convert_case::Case::Title)
    }

    pub fn window() -> Window {
        Window {
            title: "Toast to the Red Queen (hypr: float)".to_string(),
            name: Some(format!(
                "{}.{}.{}",
                Self::APP_QUALIFIER,
                Self::APP_ORGANIZATION,
                Self::APP_NAME,
            )),
            resizable: false,
            fit_canvas_to_parent: cfg!(target_arch = "wasm32"),
            ..default()
        }
    }
}

pub struct Plugins {
    config: AppConfig,
    mobile_test: Option<MobileResolutionTest>,
}

impl Plugins {
    pub fn new(config: AppConfig, mobile_test: Option<MobileResolutionTest>) -> Self {
        Self {
            config,
            mobile_test,
        }
    }
}

impl PluginGroup for Plugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        let mut window_plugin = WindowPlugin::from(self.config.window.clone());
        if let (Some(test), Some(window)) =
            (self.mobile_test, window_plugin.primary_window.as_mut())
        {
            let (width, height) = test.resolution();
            window.resolution = WindowResolution::new(width, height);
        }

        let default_plugins = DefaultPlugins
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .set(window_plugin);

        let builder = bevy::app::PluginGroupBuilder::start::<Self>()
            .add(ConfigPlugin(self.config))
            .add_group(default_plugins)
            .add(I18nPlugin::with_config(I18nConfig {
                messages_folder: "assets/locales".to_string(),
                default_lang: "en".to_string(),
                fallback_lang: "en".to_string(),
                ..Default::default()
            }))
            .add_group(states::StatePlugins)
            .add_group(data::DataPlugins)
            .add(ui::UiRootPlugin)
            .add(camera::CameraPlugin)
            .add(gameplay::RoundFlowPlugin)
            .add_group(menu::MenuPlugins);

        #[cfg(any(debug_assertions, feature = "debug"))]
        let builder = builder.add(prototyping::PrototypingPlugin);

        builder
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum MobileResolutionTest {
    // iPhone
    IphoneSe,
    Iphone13Mini,
    #[default]
    Iphone15,
    Iphone15Pro,
    Iphone15ProMax,

    // Android
    AndroidCompact,
    AndroidStandard,
    AndroidLarge,
    AndroidXLarge,

    // Tablets
    IpadMini,
    Ipad,
    IpadPro11,
    IpadPro13,
}

impl MobileResolutionTest {
    pub const fn resolution(self) -> (u32, u32) {
        match self {
            Self::IphoneSe => (375, 667),
            Self::Iphone13Mini => (375, 812),
            Self::Iphone15 => (393, 852),
            Self::Iphone15Pro => (402, 874),
            Self::Iphone15ProMax => (430, 932),

            Self::AndroidCompact => (360, 800),
            Self::AndroidStandard => (393, 873),
            Self::AndroidLarge => (412, 915),
            Self::AndroidXLarge => (432, 960),

            Self::IpadMini => (768, 1024),
            Self::Ipad => (820, 1180),
            Self::IpadPro11 => (834, 1194),
            Self::IpadPro13 => (1032, 1376),
        }
    }
}
