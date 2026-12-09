//! «Настройки+» — каталог быстрых переходов в системные настройки Android.

pub mod catalog;
mod app;
mod launcher;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(android_app);
        })),
        ..Default::default()
    };

    eframe::run_native(
        "Настройки+",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
    .expect("не удалось запустить интерфейс");
}
