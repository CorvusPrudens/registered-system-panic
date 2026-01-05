use bevy_ecs::{lifecycle::HookContext, prelude::*, system::SystemId, world::DeferredWorld};

fn main() {
    let mut world = World::new();

    let system_cleanup = world.spawn_empty().id();
    let system_id = world.register_system(move |mut commands: Commands| {
        commands.entity(system_cleanup).despawn();
    });
    world
        .entity_mut(system_cleanup)
        .insert(SystemCleanup(system_id));

    world.run_system(system_id).unwrap();
}

#[derive(Component)]
#[component(on_replace = Self::on_replace)]
struct SystemCleanup(SystemId);

impl SystemCleanup {
    fn on_replace(mut world: DeferredWorld, context: HookContext) {
        let system = world.get_mut::<Self>(context.entity).unwrap().0;
        world.commands().unregister_system(system);
    }
}
