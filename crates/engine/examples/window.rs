use engine::prelude::*;

use engine::desktop::{
    WindowConfig,
    run_desktop,
};

use engine::render::Color;

struct DemoPlugin;

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, animate_color);
    }
}

fn animate_color(
    time: Res<Time>,
    mut clear_color: ResMut<ClearColor>,
) {
    let t = time.elapsed_secs_f64();

    clear_color.0 = Color {
        r: t.sin() * 0.5 + 0.5,
        g: (t + 2.0).sin() * 0.5 + 0.5,
        b: (t + 4.0).sin() * 0.5 + 0.5,
        a: 1.0,
    };
}

fn main() {
    let mut app = create_app();

    app.add_plugins(DemoPlugin);

    engine::platform::block_on(
        run_desktop(
            app,
            WindowConfig::default(),
        )
    ).expect("Engine failed");
}