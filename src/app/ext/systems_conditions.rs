use ::bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::{
    ecs::{
        change_detection::DetectChanges,
        message::Message,
        resource::Resource,
        schedule::{
            Chain, GraphInfo, Schedulable, ScheduleConfigs,
            common_conditions::{not, on_message, resource_changed, resource_exists},
        },
        system::Res,
    },
    state::{condition::state_changed, state::States},
};

#[allow(dead_code)]
pub trait SystemConditionExt<T, Marker>: IntoScheduleConfigs<T, Marker>
where
    T: Schedulable<Metadata = GraphInfo, GroupMetadata = Chain>,
{
    /// Runs a system if a resource has changed.
    fn if_resource_changed<R: Resource>(self) -> ScheduleConfigs<T> {
        self.run_if(resource_changed::<R>)
    }

    /// Runs a system if a resource has not changed.
    fn if_resource_not_changed<R: Resource>(self) -> ScheduleConfigs<T> {
        self.run_if(not(resource_changed::<R>))
    }

    /// Run the system if resource A has changed and resource B has not changed.
    fn if_only_resource_changed<A: Resource, B: Resource>(self) -> ScheduleConfigs<T> {
        self.run_if(|a: Res<A>, b: Res<B>| a.is_changed() && !b.is_changed())
    }

    /// Runs a system if resource `R` currently exists in the world.
    fn if_resource_exists<R: Resource>(self) -> ScheduleConfigs<T> {
        self.run_if(resource_exists::<R>)
    }

    /// Runs a system if at least one message of type `M` is waiting to be read.
    fn if_on_message<M: Message>(self) -> ScheduleConfigs<T> {
        self.run_if(on_message::<M>)
    }

    /// Runs a system if state `S` changed this frame.
    fn if_state_changed<S: States>(self) -> ScheduleConfigs<T> {
        self.run_if(state_changed::<S>)
    }
}

impl<S, T, Marker> SystemConditionExt<T, Marker> for S
where
    S: IntoScheduleConfigs<T, Marker>,
    T: Schedulable<Metadata = GraphInfo, GroupMetadata = Chain>,
{
}
