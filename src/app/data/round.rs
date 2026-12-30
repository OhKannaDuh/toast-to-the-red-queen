use bevy::{
    asset::Handle,
    ecs::{
        resource::Resource,
        system::{Commands, Res, ResMut, SystemParam},
    },
    image::Image,
};
use dawns_states::StateTransition;
use serde::{Deserialize, Serialize};

use crate::app::{
    data::{
        lobby::{LobbyInfo, PlayerNames, Seat},
        operation::OperationAssets,
        protocol::ProtocolAssets,
        role::{Role, RoleAssets},
    },
    persistance::SavedSession,
    states::round::RoundState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource, Default)]
pub struct CurrentRound(pub u32);

impl CurrentRound {
    pub fn new(round: u32) -> Self {
        Self(round)
    }

    pub fn advance(mut current: ResMut<Self>) {
        current.0 += 1;
    }

    pub fn get(&self) -> u32 {
        self.0
    }
}

#[derive(SystemParam)]
pub struct RoundSeedHelper<'w> {
    pub lobby: Res<'w, LobbyInfo>,
    pub round: Res<'w, CurrentRound>,
}

#[derive(Debug, Clone, Resource, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct RoundData {
    pub director_seat_index: usize,
    pub director_name: String,
    pub red_queen_seat_index: usize,
    pub red_queen_name: String,
    pub red_agent_seat_indices: Vec<usize>,
    pub red_agent_names: Vec<String>,
    pub operative_seat_indices: Vec<usize>,
    pub operative_names: Vec<String>,
    // Name, Role (indexed by seat)
    pub player_info: Vec<(String, Role)>,
    pub current_role: Role,
    #[serde(skip)]
    pub role_card_back: Handle<Image>,
    #[serde(skip)]
    pub role_card_front: Handle<Image>,
    pub protocol_key: Option<String>,
    #[serde(skip)]
    pub protocol_image: Handle<Image>,
    pub operation_key: Option<String>,
    #[serde(skip)]
    pub operation_image: Handle<Image>,
}

#[allow(dead_code)]
impl RoundData {
    pub fn build(
        mut commands: Commands,
        seed_helper: RoundSeedHelper,
        players: Res<PlayerNames>,
        seat: Res<Seat>,
        role_assets: Res<RoleAssets>,
        protocol_assets: Res<ProtocolAssets>,
        operation_assets: Res<OperationAssets>,
    ) {
        let count = players.0.len();
        debug_assert!(count > 0, "cannot build RoundData with no players");

        let seed = seed_helper.seed();
        let director_seat_index = (seed_helper.round.0 as usize) % count;
        let director_name = players.0[director_seat_index].clone();

        let red_agent_count = match count {
            0..=3 => 0,
            4..=6 => 1,
            _ => 2,
        };

        let mut roles = Vec::with_capacity(count);
        roles.push(Role::RedQueen);
        roles.extend(std::iter::repeat_n(Role::RedAgent, red_agent_count));
        while roles.len() < count {
            roles.push(Role::Operative);
        }

        let mut role_rng = seed;
        role_rng.shuffle(&mut roles);

        let mut red_queen_seat_index = 0;
        let mut red_queen_name = String::new();
        let mut red_agent_seat_indices = Vec::new();
        let mut red_agent_names = Vec::new();
        let mut operative_seat_indices = Vec::new();
        let mut operative_names = Vec::new();
        let mut player_info = Vec::with_capacity(count);

        for (index, (name, role)) in players.0.iter().cloned().zip(roles).enumerate() {
            match role {
                Role::RedQueen => {
                    red_queen_seat_index = index;
                    red_queen_name = name.clone();
                }
                Role::RedAgent => {
                    red_agent_seat_indices.push(index);
                    red_agent_names.push(name.clone());
                }
                Role::Operative => {
                    operative_seat_indices.push(index);
                    operative_names.push(name.clone());
                }
            }
            player_info.push((name, role));
        }

        let local_seat = seat.0 % count;
        let current_role = player_info[local_seat].1;

        let role_card_back = role_assets.back().clone();
        let role_card_front = role_assets.front(current_role);

        let (protocol_key, protocol_image) = if current_role.is_red_queen() {
            match protocol_assets.draw(seed) {
                Some((key, handle)) => (Some(key.to_owned()), handle.clone()),
                None => (None, protocol_assets.back().clone()),
            }
        } else {
            (None, protocol_assets.back().clone())
        };

        let (operation_key, operation_image) = if local_seat == director_seat_index {
            match operation_assets.draw(seed) {
                Some((key, handle)) => (Some(key.to_owned()), handle.clone()),
                None => (None, operation_assets.back().clone()),
            }
        } else {
            (None, operation_assets.back().clone())
        };

        commands.insert_resource(Self {
            director_seat_index,
            director_name,
            red_queen_seat_index,
            red_queen_name,
            red_agent_seat_indices,
            red_agent_names,
            operative_seat_indices,
            operative_names,
            player_info,
            current_role,
            role_card_back,
            role_card_front: role_card_front.clone(),
            protocol_key,
            protocol_image,
            operation_key,
            operation_image,
        });
    }

    pub fn hydrate(
        &mut self,
        room_code: &str,
        round: u32,
        seat: usize,
        role_assets: &RoleAssets,
        protocol_assets: &ProtocolAssets,
        operation_assets: &OperationAssets,
    ) {
        let count = self.player_info.len();
        let seed = RoundSeed::from_seed_parts(room_code, count, round);
        let local_seat = seat % count;

        self.role_card_back = role_assets.back().clone();
        self.role_card_front = role_assets.front(self.current_role).clone();

        self.protocol_image = if self.current_role.is_red_queen() {
            protocol_assets
                .draw(seed)
                .map(|(_, handle)| handle.clone())
                .unwrap_or_else(|| protocol_assets.back().clone())
        } else {
            protocol_assets.back().clone()
        };

        self.operation_image = if local_seat == self.director_seat_index {
            operation_assets
                .draw(seed)
                .map(|(_, handle)| handle.clone())
                .unwrap_or_else(|| operation_assets.back().clone())
        } else {
            operation_assets.back().clone()
        };
    }

    pub fn cleanup(mut commands: Commands) {
        commands.remove_resource::<Self>();
    }

    pub fn is_red_queen(&self) -> bool {
        self.current_role.is_red_queen()
    }

    pub fn is_director(&self) -> bool {
        self.operation_key.is_some()
    }

    pub fn player_count(&self) -> usize {
        self.player_info.len()
    }

    pub fn role_at(&self, seat_index: usize) -> Option<Role> {
        self.player_info.get(seat_index).map(|(_, role)| *role)
    }

    pub fn name_at(&self, seat_index: usize) -> Option<&str> {
        self.player_info
            .get(seat_index)
            .map(|(name, _)| name.as_str())
    }

    pub fn red_agents_label(&self) -> String {
        if self.red_agent_names.is_empty() {
            "None".to_string()
        } else {
            self.red_agent_names.join(", ")
        }
    }

    pub fn red_agents_count(&self) -> usize {
        self.red_agent_names.len()
    }
}

impl RoundSeedHelper<'_> {
    pub fn seed(&self) -> RoundSeed {
        RoundSeed::from_seed_parts(&self.lobby.code, self.lobby.player_count, self.round.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RoundSeed(pub u64);

impl RoundSeed {
    pub fn from_seed_parts(room_code: &str, player_count: usize, round: u32) -> Self {
        // Fixed FNV-1a 64-bit hash so results match across WASM and native
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in room_code.trim().to_ascii_uppercase().bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        for value in [player_count as u64, u64::from(round)] {
            for byte in value.to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        }
        Self(hash)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct PendingRestore(pub SavedSession);

impl PendingRestore {
    pub fn try_restore_or_advance(
        mut commands: Commands,
        pending: Option<Res<PendingRestore>>,
        role_assets: Res<RoleAssets>,
        protocol_assets: Res<ProtocolAssets>,
        operation_assets: Res<OperationAssets>,
        mut state: StateTransition<RoundState>,
    ) {
        let Some(pending) = pending else {
            state.next();
            return;
        };

        let session = pending.0.clone();
        commands.remove_resource::<PendingRestore>();

        commands.insert_resource(LobbyInfo {
            code: session.room_code.clone(),
            player_count: session.round_data.player_info.len(),
        });

        commands.insert_resource(Seat(session.seat));
        commands.insert_resource(CurrentRound(session.round));

        let names: Vec<String> = session
            .round_data
            .player_info
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        commands.insert_resource(PlayerNames::new(names));

        let mut round_data = session.round_data.clone();
        round_data.hydrate(
            &session.room_code,
            session.round,
            session.seat,
            &role_assets,
            &protocol_assets,
            &operation_assets,
        );

        commands.insert_resource(round_data);

        if let Some(running_operation_data) = session.running_operation_data {
            commands.insert_resource(running_operation_data);
        }

        state.set(session.round_state);
    }
}
