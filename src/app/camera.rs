use bevy::{
    app::{App, Plugin},
    camera::Camera2d,
    ecs::system::Commands,
};

use crate::app::states::app::AppStateAppExt;

pub struct CameraPlugin;
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.on_exit_app_loading(spawn_camera);
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
