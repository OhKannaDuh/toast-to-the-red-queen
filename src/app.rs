use bevy::{
    DefaultPlugins,
    app::PluginGroup,
    asset::{AssetMetaCheck, AssetPlugin},
    utils::default,
    window::{Window, WindowPlugin, WindowResolution},
};
use clap::ValueEnum;

pub mod data;
pub mod scene;
pub mod states;

pub mod theme;
pub mod ui;

mod camera;
mod gameplay;
mod menu;

#[cfg(debug_assertions)]
mod prototyping;

#[derive(Default)]
pub struct Plugins(Option<MobileResolutionTest>);
impl Plugins {
    pub fn new(mobile_test: Option<MobileResolutionTest>) -> Self {
        Self(mobile_test)
    }
}

impl PluginGroup for Plugins {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        let builder = bevy::app::PluginGroupBuilder::start::<Self>()
            .add_group(default_plugins(self.0))
            .add_group(states::StatePlugins)
            .add_group(data::DataPlugins)
            .add(ui::UiRootPlugin)
            .add(camera::CameraPlugin)
            .add(gameplay::RoundFlowPlugin)
            .add_group(menu::MenuPlugins);

        #[cfg(debug_assertions)]
        let builder = builder.add(prototyping::PrototypingPlugin);

        builder
    }
}

fn default_plugins(mobile_test: Option<MobileResolutionTest>) -> impl PluginGroup {
    DefaultPlugins
        .set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        })
        .set(WindowPlugin {
            primary_window: Some(Window {
                resolution: match mobile_test {
                    Some(test) => {
                        let (width, height) = test.resolution();
                        WindowResolution::new(width, height)
                    }
                    None => WindowResolution::default(),
                },
                title: "Toast to the Red Queen (hypr: float)".to_string(),
                resizable: false,
                fit_canvas_to_parent: cfg!(target_arch = "wasm32"),
                ..default()
            }),
            ..default()
        })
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
