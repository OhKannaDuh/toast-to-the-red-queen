use bevy::{
    asset::Handle,
    ecs::{
        resource::Resource,
        system::{Commands, Res, ResMut, SystemParam},
    },
    image::Image,
};

use crate::app::data::{
    lobby::{LobbyInfo, PlayerNames, Seat},
    operation::OperationAssets,
    protocol::ProtocolAssets,
    role::{Role, RoleAssets},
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
}

#[derive(SystemParam)]
pub struct RoundSeedHelper<'w> {
    pub lobby: Res<'w, LobbyInfo>,
    pub round: Res<'w, CurrentRound>,
}

#[derive(Debug, Clone, Resource)]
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
    pub role_card_back: Handle<Image>,
    pub role_card_front: Handle<Image>,
    pub protocol_key: Option<String>,
    pub protocol_image: Handle<Image>,
    pub operation_key: Option<String>,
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
