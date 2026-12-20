#[allow(unused_extern_crates)]
extern crate self as rynthvx;

pub mod agent_bridge;
pub mod app;
pub mod audio_analysis;
pub use eframe;
pub mod clipboard;
pub mod crash_log;
pub mod editor;
pub mod i18n;
pub mod midi;
pub mod model;
pub mod platform;
pub mod plugin;
pub mod project_import;
pub mod scripting;
pub mod settings_store;
pub mod storage;
pub mod style_presets;
pub mod synthesis;
pub mod ui;

mod update;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    if let Some(data_dir) = android_app.internal_data_path() {
        let _ = std::fs::create_dir_all(&data_dir);
        unsafe {
            std::env::set_var("HOME", &data_dir);
            std::env::set_var("XDG_CONFIG_HOME", data_dir.join("config"));
        }
    }
    crash_log::install();
    let (preferences, preferences_error) = match settings_store::path("preferences.json")
        .and_then(|path| ui::settings::Preferences::load(&path))
    {
        Ok(preferences) => (preferences, None),
        Err(error) => (ui::settings::Preferences::default(), Some(error)),
    };
    let graphics_backend = preferences.graphics_backend;
    let mut gpu = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    gpu.instance_descriptor.backends = graphics_backend.backends();
    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(gpu),
            surface: eframe::egui_wgpu::SurfaceConfig {
                present_mode: wgpu::PresentMode::Fifo,
                ..eframe::egui_wgpu::SurfaceConfig::HIGH_THROUGHPUT
            },
            ..Default::default()
        },
        ..Default::default()
    };
    let _ = eframe::run_native(
        "RynthVX",
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::App::new(
                cc,
                None,
                preferences,
                preferences_error,
                graphics_backend,
            )))
        }),
    );
}
