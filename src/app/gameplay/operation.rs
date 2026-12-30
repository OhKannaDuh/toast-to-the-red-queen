use bevy::{
    app::{App, Plugin},
    ecs::{
        message::MessageWriter,
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, If, Local, Res, ResMut},
    },
    time::{Time, Timer, TimerMode},
};
use serde::{Deserialize, Serialize};

use crate::app::{
    data::round::RoundData,
    ext::SystemConditionExt,
    gameplay::operation::operation_timer::{OPERATION_DURATION_SECS, OperationTimer},
    i18n::scopes::OperationI18N,
    persistance::SaveSession,
    states::round::{RoundState, RoundStateAppExt},
    theme::ThemeUiCommandsExt,
    ui::UiSlots,
};

mod card_peek;
mod operation_timer;
mod player_tally;

#[derive(Debug, Clone, Resource, Serialize, Deserialize)]
pub struct RunningOperationData {
    pub tallies: Vec<u32>,
    pub is_director: bool,
    pub is_timer_running: bool,
    pub timer_remaining_ms: Option<u64>,
    pub timer_ends_at_ms: Option<f64>,
}

impl RunningOperationData {
    fn fresh(player_count: usize, is_director: bool) -> Self {
        Self {
            tallies: vec![0; player_count],
            is_director,
            is_timer_running: true,
            timer_remaining_ms: is_director.then_some((OPERATION_DURATION_SECS * 1000.0) as u64),
            timer_ends_at_ms: None,
        }
    }

    fn sync_timer(&mut self, timer: Option<&OperationTimer>) {
        let Some(timer) = timer else {
            self.is_timer_running = false;
            self.timer_remaining_ms = None;
            self.timer_ends_at_ms = None;
            return;
        };

        let now_running = timer.is_running();
        if self.is_timer_running != now_running {
            self.is_timer_running = now_running;
            self.timer_ends_at_ms = now_running.then(|| timer.end_at_ms(now_ms()));
        }
        self.timer_remaining_ms = Some(timer.remaining_ms());
    }
}

pub struct OperationPlugin;
impl Plugin for OperationPlugin {
    fn build(&self, app: &mut App) {
        app.on_enter_round_operation(
            (
                init_running_operation_data,
                spawn_operation_screen,
                card_peek::spawn_card_peek_bar,
            )
                .chain(),
        );

        app.on_update_round_operation(
            (
                operation_timer::tick_director_timer,
                update_running_operation_data,
                periodic_save.if_resource_exists::<RoundData>(),
            )
                .chain(),
        );

        app.on_exit_round_operation((
            operation_timer::cleanup_director_timer,
            player_tally::cleanup_player_tallies,
            clear_running_operation_data,
        ));
    }
}

fn spawn_operation_screen(
    mut commands: Commands,
    slots: Res<UiSlots>,
    data: Res<RoundData>,
    running_operation_data: Res<RunningOperationData>,
    t: OperationI18N,
) {
    let is_director = data.is_director();
    if is_director {
        let timer =
            OperationTimer::from_running_operation(&running_operation_data).unwrap_or_default();

        commands.insert_resource(timer);
    }

    let tallies = player_tally::PlayerTallies::from_running_operation(&running_operation_data);
    commands.insert_resource(tallies.clone());

    commands
        .ui_body(&slots, RoundState::Operation)
        .with_children(|body| {
            operation_timer::spawn_timer_section(
                body,
                is_director,
                t,
                running_operation_data.is_timer_running,
            );
            player_tally::spawn_tally_section(body, &data, &tallies);
        });
}

fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0)
    }
}

#[derive(Resource)]
struct SaveTimer(pub Timer);

impl Default for SaveTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(5.0, TimerMode::Repeating))
    }
}

fn init_running_operation_data(
    mut commands: Commands,
    data: Res<RoundData>,
    existing: Option<Res<RunningOperationData>>,
    mut writer: MessageWriter<SaveSession>,
) {
    if existing.is_none() {
        let running_op = RunningOperationData::fresh(data.player_info.len(), data.is_director());
        commands.insert_resource(running_op);
    }
    writer.write(SaveSession::Save);
}

fn update_running_operation_data(
    mut running_op: If<ResMut<RunningOperationData>>,
    timer: Option<Res<OperationTimer>>,
    tally: Option<Res<player_tally::PlayerTallies>>,
    mut writer: MessageWriter<SaveSession>,
) {
    let was_running = running_op.is_timer_running;
    running_op.sync_timer(timer.as_deref());

    let mut dirty = running_op.is_timer_running != was_running;

    if let Some(tally) = tally
        && running_op.tallies != tally.all()
    {
        running_op.tallies = tally.all().to_vec();
        dirty = true;
    }

    if dirty {
        writer.write(SaveSession::Save);
    }
}

fn periodic_save(
    time: Res<Time>,
    mut save_timer: Local<SaveTimer>,
    op_timer: Option<Res<OperationTimer>>,
    mut writer: MessageWriter<SaveSession>,
) {
    let Some(_) = op_timer.filter(|t| t.is_running()) else {
        return;
    };

    if save_timer.0.tick(time.delta()).just_finished() {
        writer.write(SaveSession::Save);
    }
}

fn clear_running_operation_data(mut commands: Commands) {
    commands.remove_resource::<RunningOperationData>();
}
