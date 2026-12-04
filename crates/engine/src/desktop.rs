use crate::input::{InputPlugin, InputState};
use crate::platform::{Event, Window, input_bridge::apply_input_event, next_frame};
use crate::prelude::*;
use crate::render::{RenderEntry, sprite_gpu::SpriteGpu};
use crate::render2d::{ExtractSprites, RenderFrame, SpritePlugin, Viewport};

pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}
impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "StarfishEngine".into(),
            width: 1280,
            height: 720,
        }
    }
}
pub async fn run_desktop(
    mut app: App,
    config: WindowConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut window = Window::builder()
        .title(&config.title)
        .size((config.width, config.height))
        .build()
        .expect("Failed to create window");
    let (context, _access, mut surface) =
        RenderEntry::async_new(&window, Default::default(), Default::default()).await?;
    let mut gpu = SpriteGpu::new(&context, &surface);
    if !app.is_plugin_added::<InputPlugin>() {
        app.add_plugins(InputPlugin);
    }
    if !app.is_plugin_added::<SpritePlugin>() {
        app.add_plugins(SpritePlugin);
    }
    app.init_resource::<ClearColor>();
    prepare_app(&mut app);
    let mut drawable = true;
    loop {
        let mut resize = None;
        {
            let mut input = app.world_mut().resource_mut::<InputState>();
            input.begin_frame();
            while let Some(event) = window.poll_event() {
                apply_input_event(&mut input, &event);
                match event {
                    Event::CloseRequested => return Ok(()),
                    Event::Resized { width, height } => {
                        resize = Some((width, height));
                    }
                    _ => {}
                }
            }
        }
        if let Some((w, h)) = resize {
            drawable = w > 0 && h > 0;
            if drawable {
                surface.resize(w, h);
            }
        }
        let (width, height) = if drawable { surface.size() } else { (0, 0) };
        {
            let mut viewport = app.world_mut().resource_mut::<Viewport>();
            if viewport.width != width || viewport.height != height {
                *viewport = Viewport { width, height };
            }
        }
        app.update();
        if app.should_exit().is_some() {
            return Ok(());
        }
        let color = app.world().resource::<ClearColor>().0;
        if drawable && surface.begin_frame(color, 1.0) {
            app.world_mut().run_schedule(ExtractSprites);
            gpu.draw(
                &context,
                &mut surface,
                app.world().resource::<RenderFrame>(),
            )?;
            surface.present();
        } else {
            // Prevent a busy loop when the surface is temporarily unavailable.
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        next_frame().await;
    }
}
