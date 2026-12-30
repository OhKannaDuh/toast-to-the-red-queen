use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};

use crate::app::{
    data::round::RoundData,
    ext::StringExt,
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
    t: OperationRevealI18N,
) {
    let is_director = data.is_director();

    let status_text = if is_director {
        t.director_instructions_label()
    } else {
        t.player_instructions_label(&data.director_name)
    };

    let button_label = if is_director {
        t.start_button_label().upper()
    } else {
        t.ready_button_label().upper()
    };

    commands
        .ui_body(&slots, RoundState::OperationReveal)
        .with_children(|root| {
            root.operation_card(data.operation_image.clone());
            root.text(&status_text);
            root.bottom_button(&button_label);
        });
}
