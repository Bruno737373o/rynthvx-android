#[allow(unused_extern_crates)]
extern crate self as rynthvx;

pub mod c_bridge;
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
fn enable_immersive_mode(android_app: &winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::activity::WindowManagerFlags;
    android_app.set_window_flags(WindowManagerFlags::FULLSCREEN, WindowManagerFlags::empty());

    let vm_ptr = android_app.vm_as_ptr();
    let activity_ptr = android_app.activity_as_ptr();
    if vm_ptr.is_null() || activity_ptr.is_null() {
        return;
    }

    // SYSTEM_UI_FLAG_IMMERSIVE_STICKY | FULLSCREEN | HIDE_NAVIGATION
    // | LAYOUT_STABLE | LAYOUT_HIDE_NAVIGATION | LAYOUT_FULLSCREEN = 0x1706
    const IMMERSIVE_FLAGS: i32 = 0x1706;

    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr.cast()) };
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        use jni::{jni_sig, jni_str, objects::{JObject, JValue}};
        let activity = unsafe { JObject::from_raw(&*env, activity_ptr.cast()) };
        let window = env
            .call_method(
                &activity,
                jni_str!("getWindow"),
                jni_sig!("()Landroid/view/Window;"),
                &[],
            )?
            .into_object()?;
        let decor = env
            .call_method(
                &window,
                jni_str!("getDecorView"),
                jni_sig!("()Landroid/view/View;"),
                &[],
            )?
            .into_object()?;
        env.call_method(
            &decor,
            jni_str!("setSystemUiVisibility"),
            jni_sig!("(I)V"),
            &[JValue::Int(IMMERSIVE_FLAGS)],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    enable_immersive_mode(&android_app);

    let data_dir = android_app
        .external_data_path()
        .or_else(|| android_app.internal_data_path());

    if let Some(data_dir) = data_dir {
        let config_dir = data_dir.join("config");
        let library_dir = config_dir.join("RynthV").join("Library");
        for sub in ["Voices", "Phonemes", "Instruments", "Pronunciation Models"] {
            let _ = std::fs::create_dir_all(library_dir.join(sub));
        }
        unsafe {
            std::env::set_var("HOME", &data_dir);
            std::env::set_var("XDG_CONFIG_HOME", &config_dir);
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
