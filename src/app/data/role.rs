use bevy::{
    app::Plugin,
    asset::{AssetServer, Handle},
    ecs::{
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Res},
    },
    image::Image,
};
use dawns_states::TransitionableState;
use serde::{Deserialize, Serialize};

use crate::app::states::loading::{LoadingState, LoadingStateAppExt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    RedQueen,
    RedAgent,
    Operative,
}

#[allow(dead_code)]
impl Role {
    pub fn is_red_queen(&self) -> bool {
        *self == Role::RedQueen
    }

    pub fn is_red_agent(&self) -> bool {
        *self == Role::RedAgent
    }

    pub fn is_operative(&self) -> bool {
        *self == Role::Operative
    }
}

#[derive(Debug, Clone, Resource)]
pub struct RoleAssets {
    card_back: Handle<Image>,
    red_queen_front: Handle<Image>,
    red_agent_front: Handle<Image>,
    operative_front: Handle<Image>,
}

#[allow(dead_code)]
impl RoleAssets {
    pub fn load(mut commands: Commands, asset_server: Res<AssetServer>) {
        let role_assets = RoleAssets {
            card_back: asset_server.load("cards/role/back.png"),
            red_queen_front: asset_server.load("cards/role/red-queen.png"),
            red_agent_front: asset_server.load("cards/role/red-agent.png"),
            operative_front: asset_server.load("cards/role/operative.png"),
        };

        commands.insert_resource(role_assets);
    }

    pub fn back(&self) -> &Handle<Image> {
        &self.card_back
    }

    pub fn front(&self, role: Role) -> &Handle<Image> {
        match role {
            Role::RedQueen => &self.red_queen_front,
            Role::RedAgent => &self.red_agent_front,
            Role::Operative => &self.operative_front,
        }
    }

    pub fn red_queen_front(&self) -> &Handle<Image> {
        &self.red_queen_front
    }

    pub fn red_agent_front(&self) -> &Handle<Image> {
        &self.red_agent_front
    }

    pub fn operative_front(&self) -> &Handle<Image> {
        &self.operative_front
    }
}

pub struct RolePlugin;
impl Plugin for RolePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.on_enter_loading_role((RoleAssets::load, LoadingState::advance).chain());
    }
}
