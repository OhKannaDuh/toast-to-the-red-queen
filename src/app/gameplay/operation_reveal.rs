use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};
use bevy_intl::i18n_args;

use crate::app::{
    data::round::RoundData,
    i18n::scopes::OperationRevealI18N,
    states::round::{RoundState, RoundStateAppExt},
    theme::{ThemeUiCommandsExt, UiSpawnerExt},
    ui::UiSlots,
};

pub struct OperationRevealPlugin;
impl Plugin for OperationRevealPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_operation_reveal(reveal_operation);
    }
}

fn reveal_operation(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    // i18n: Res<I18n>,
    t: OperationRevealI18N,
) {
    let is_director = data.is_director();

    let status_text = if is_director {
        t.t("director_instructions.label")
    } else {
        t.t_with_args(
            "player_instructions.label",
            i18n_args! {
                director_name = data.director_name,
            },
        )
    };

    let button_label = if is_director {
        t.tu("start_button.label")
    } else {
        t.tu("ready_button.label")
    };

    commands
        .ui_body(&slots, RoundState::OperationReveal)
        .with_children(|root| {
            root.operation_card(data.operation_image.clone());
            root.text(&status_text);
            root.bottom_button(&button_label);
        });
}
