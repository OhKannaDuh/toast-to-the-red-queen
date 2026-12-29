use ::bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::{
    change_detection::DetectChanges,
    resource::Resource,
    schedule::{
        Chain, GraphInfo, Schedulable, ScheduleConfigs,
        common_conditions::{not, resource_changed},
    },
    system::Res,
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
}

impl<S, T, Marker> SystemConditionExt<T, Marker> for S
where
    S: IntoScheduleConfigs<T, Marker>,
    T: Schedulable<Metadata = GraphInfo, GroupMetadata = Chain>,
{
}
