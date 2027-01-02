#[cfg(feature = "hot-reload")]
extern crate self as soundlore_lib;
#[cfg(feature = "hot-reload")]
include!("lib.rs");

use std::process::exit;

use iced::{Size, window};
use iced_aw::ICED_AW_FONT_BYTES;
use rfd::{MessageDialog, MessageLevel};
use soundlore_lib::{
    app::App,
    database::initialize_database,
    instance::{SingleInstanceLock, SingleInstanceLockError},
    log::initialize_logging,
    playback::{controller::PlaybackController, engine::AudioEngine},
    ui::theme::Theme,
};
use tracing::{error, info};

fn main() -> iced::Result {
    #[cfg(debug_assertions)]
    let _ = dotenvy::dotenv();

    let _worker_guard = initialize_logging();

    info!(version = env!("CARGO_PKG_VERSION"), "Starting application.");

    let _single_instance_lock: SingleInstanceLock = match SingleInstanceLock::build() {
        Ok(single_instance_lock) => single_instance_lock,
        Err(SingleInstanceLockError::ExistingInstanceDetected) => {
            info!("Detected an existing instance of the application");

            // Issue commands to the existing instance through here.

            exit(0);
        }
        Err(error) => {
            error!("Failed to create a single instance lock: {error}");
            exit(1);
        }
    };

    let runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");

    let pool = match runtime.block_on(initialize_database()) {
        Ok(pool) => pool,
        Err(error) => {
            error!("Failed to initialize database {:?}", error);

            MessageDialog::new()
                .set_title("Soundlore")
                .set_description("Something went wrong while initializing the app.".to_string())
                .set_level(MessageLevel::Error)
                .show();

            exit(1);
        }
    };

    iced::application(
        move || {
            let playback_controller = PlaybackController::new(Box::new(AudioEngine::new()));

            App::new(pool.clone(), Theme::default(), 1.00, playback_controller)
        },
        App::update,
        App::view,
    )
    .title(App::title)
    .theme(App::theme)
    .subscription(App::subscription)
    .scale_factor(|app: &App| app.scale_factor())
    .window(window::Settings {
        maximized: true,
        size: Size::new(1024.0, 768.0),
        ..Default::default()
    })
    .font(ICED_AW_FONT_BYTES)
    .font(include_bytes!("../fonts/music-player-icons.ttf"))
    .run()
}
