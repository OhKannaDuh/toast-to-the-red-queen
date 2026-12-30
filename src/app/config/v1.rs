use bevy::{app::Plugin, ecs::resource::Resource};
use bevy_intl::I18nPlugin;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Resource)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub locale: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self { locale: None }
    }
}

impl From<Config> for bevy_intl::I18nPlugin {
    fn from(value: Config) -> Self {
        I18nPlugin::with_config(bevy_intl::I18nConfig {
            messages_folder: "assets/locales".into(),
            default_lang: value.locale.unwrap_or_else(|| "en".into()),
            fallback_lang: "en".into(),
            ..Default::default()
        })
    }
}

impl Plugin for Config {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.insert_resource(self.clone());

        app.add_plugins(I18nPlugin::from(self.clone()));
    }
}
