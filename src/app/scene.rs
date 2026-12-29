use bevy::{
    ecs::name::Name,
    scene::{Scene, bsn},
    state::{state::States, state_scoped::DespawnOnExit},
};

#[allow(dead_code)]
pub trait SceneEntitySpawner {
    fn name() -> &'static str {
        let full = std::any::type_name::<Self>();
        full.rsplit("::").next().unwrap_or(full)
    }

    fn spawn(name: &'static str, scene: impl Scene) -> impl Scene {
        Self::named_scene(format!("{} - {}", Self::name(), name), scene)
    }

    fn named_scene(name: String, scene: impl Scene) -> impl Scene {
        bsn! {
            Name::new(name)
            @scene
        }
    }
}

#[allow(dead_code)]
pub trait StateSceneEntitySpawner {
    type State: States + Clone + Default + Unpin;

    fn state() -> Self::State;

    fn name() -> &'static str {
        let full = std::any::type_name::<Self>();
        full.rsplit("::").next().unwrap_or(full)
    }

    fn spawn(name: &'static str, scene: impl Scene) -> impl Scene {
        Self::named_scene(format!("{} - {}", Self::name(), name), Self::state(), scene)
    }

    fn named_scene<S: States + Clone + Default + Unpin>(
        name: String,
        state: S,
        scene: impl Scene,
    ) -> impl Scene {
        bsn! {
            Name::new(name)
            DespawnOnExit::<S>(state)
            @scene
        }
    }
}
