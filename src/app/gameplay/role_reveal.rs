use bevy::{
    app::{App, Plugin},
    ecs::{
        observer::On,
        system::{Commands, Query, Res},
    },
    picking::events::{PointerCancel, PointerPress, PointerRelease},
    ui::widget::ImageNode,
};

use crate::app::{
    data::round::RoundData,
    ext::StringExt,
    i18n::{GenericI18N, scopes::RoleRevealI18N},
    states::round::{RoundState, RoundStateAppExt},
    theme::{ThemeUiCommandsExt, UiSpawnerExt},
    ui::UiSlots,
};

pub struct RoleRevealPlugin;
impl Plugin for RoleRevealPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_role_reveal(round_role_reaveal_ui);
    }
}

fn round_role_reaveal_ui(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    t: RoleRevealI18N,
    g: GenericI18N,
) {
    let back_handle = data.role_card_back.clone();
    let front_handle = data.role_card_front.clone();

    commands
        .ui_body(&slots, RoundState::RoleReveal)
        .with_children(|root| {
            // Poker role card proportions (63.5 x 88.9 mm); hold to peek
            let reveal_front = front_handle.clone();
            let hide_back_on_release = back_handle.clone();
            let hide_back_on_cancel = back_handle.clone();

            root.role_card(back_handle.clone())
                .observe(
                    move |press: On<PointerPress>, mut images: Query<&mut ImageNode>| {
                        if let Ok(mut img) = images.get_mut(press.entity) {
                            img.image = reveal_front.clone();
                        }
                    },
                )
                .observe(
                    move |release: On<PointerRelease>, mut images: Query<&mut ImageNode>| {
                        if let Ok(mut img) = images.get_mut(release.entity) {
                            img.image = hide_back_on_release.clone();
                        }
                    },
                )
                .observe(
                    move |cancel: On<PointerCancel>, mut images: Query<&mut ImageNode>| {
                        if let Ok(mut img) = images.get_mut(cancel.entity) {
                            img.image = hide_back_on_cancel.clone();
                        }
                    },
                );

            let next_button_text = g.next_button_label().upper();

            root.text(&t.instructions_1_label());
            root.text(&t.instructions_2_label(&next_button_text));
            root.bottom_button(&next_button_text);
        });
}
