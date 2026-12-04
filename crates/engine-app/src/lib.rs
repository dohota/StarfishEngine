pub use bevy_app::*;

use bevy_time::{Fixed, Time, TimePlugin};
use engine_transform::TransformPlugin;

pub struct EngineCorePlugin;

impl Plugin for EngineCorePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            TimePlugin,
            TransformPlugin,
        ));

        app.insert_resource(
            Time::<Fixed>::from_hz(60.0)
        );
    }
}

pub fn create_app() -> App {
    let mut app = App::new();

    app.add_plugins(EngineCorePlugin);

    app
}

pub fn prepare_app(app: &mut App) {
    app.finish();
    app.cleanup();
}

pub mod prelude {
    pub use bevy_app::prelude::*;
    pub use bevy_time::{Fixed, Time, Timer, TimerMode};

    pub use crate::{
        EngineCorePlugin,
        create_app,
        prepare_app,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::prelude::*;

    #[derive(Resource, Default)]
    struct Counter(u32);

    fn increment(mut counter: ResMut<Counter>) {
        counter.0 += 1;
    }

    #[test]
    fn engine_update_works() {
        let mut app = create_app();

        app.init_resource::<Counter>();

        app.add_systems(Update, increment);

        prepare_app(&mut app);

        for _ in 0..100 {
            app.update();
        }

        assert_eq!(
            app.world().resource::<Counter>().0,
            100
        );
    }
}