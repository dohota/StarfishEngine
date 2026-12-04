use crate::prelude::*;
use crate::platform::{Event, Window, next_frame};
use crate::render::RenderEntry;

pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "StarfishEngine".to_string(),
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

    let (_context, _access, mut surface) =
        RenderEntry::async_new(
            &window,
            Default::default(),
            Default::default(),
        )
        .await
        .expect("Failed to initialize GPU");

    app.init_resource::<ClearColor>();

    prepare_app(&mut app);

    loop {
        // 1. 处理平台事件
        while let Some(event) = window.poll_event() {
            match event {
                Event::CloseRequested => {
                    return Ok(());
                }

                Event::Resized { width, height } => {
                    if width > 0 && height > 0 {
                        surface.resize(width, height);
                    }
                }

                _ => {}
            }
        }

        // 2. 更新游戏世界
        app.update();

        if app.should_exit().is_some() {
            return Ok(());
        }

        // 3. 从 ECS 提取渲染资源
        let color = app
            .world()
            .resource::<ClearColor>()
            .0;

        // // 4. 绘制
        // surface.begin_frame(color, 1.0);

        // // 5. 提交画面
        // surface.present();

        // next_frame().await;
        if surface.begin_frame(color, 1.0) {
    surface.present();
} else {
    // 桌面环境下避免渲染失败后持续空转
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::sleep(
        std::time::Duration::from_millis(16)
    );
}

next_frame().await;
    }
}