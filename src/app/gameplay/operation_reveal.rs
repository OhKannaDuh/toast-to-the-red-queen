use bevy::{
    app::{App, Plugin},
    ecs::system::{Commands, Res},
};

use crate::app::{
    data::round::RoundData,
    states::round::{RoundState, RoundStateAppExt},
    theme::{ThemeUiCommandsExt, UiSapwnerExt},
    ui::UiSlots,
};

pub struct OperationRevealPlugin;
impl Plugin for OperationRevealPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_operation_reveal(reveal_operation);
    }
}

fn reveal_operation(mut commands: Commands, slots: Res<UiSlots>, data: Res<RoundData>) {
    let is_director = data.is_director();

    let status_text = if is_director {
        "You are the Director - read this Operation aloud".to_string()
    } else {
        format!("{} is reading the Operation", data.director_name)
    };

    let button_label = if is_director {
        "START OPERATION"
    } else {
        "READY"
    };

    commands
        .ui_body(&slots, RoundState::OperationReveal)
        .with_children(|root| {
            root.operation_card(data.operation_image.clone());
            root.text(&status_text);
            root.bottom_button(button_label);
        });
}
