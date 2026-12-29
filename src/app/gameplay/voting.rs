use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};
use bevy_intl::i18n_args;

use crate::app::{
    data::{lobby::Seat, round::RoundData},
    i18n::scopes::VotingI18N,
    states::round::{RoundState, RoundStateAppExt},
    theme::{ThemeUiCommandsExt, UiSpawnerExt},
    ui::UiSlots,
};

pub struct VotingPlugin;
impl Plugin for VotingPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_voting(spawn_voting_ui);
    }
}

fn spawn_voting_ui(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    seat: Res<Seat>,
    t: VotingI18N,
) {
    let count = data.player_count();
    let start = (data.director_seat_index + 1) % count;

    let order_indices: Vec<usize> = (0..count).map(|offset| (start + offset) % count).collect();

    let local_seat = seat.0 % count;
    let position = order_indices
        .iter()
        .position(|&idx| idx == local_seat)
        .unwrap_or(0)
        + 1;

    let order_names: Vec<&str> = order_indices
        .iter()
        .filter_map(|&idx| data.name_at(idx))
        .collect();

    let prompt = t.t_with_args(
        "get_ready.label",
        i18n_args! {
            ordinal_position = ordinal(position),
        },
    );
    let order_line = order_names.join(", ");

    commands
        .ui_body(&slots, RoundState::Voting)
        .with_children(|root| {
            root.text(&prompt);
            root.text(&format!("{}:", t.t("order.label")));
            root.text(&order_line);
            root.bottom_button(&t.tu("finished_button.label"));
        });
}

fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (1, 11) | (2, 12) | (3, 13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}
