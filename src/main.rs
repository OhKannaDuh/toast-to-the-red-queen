#[cfg(all(not(debug_assertions), feature = "debug"))]
compile_error!("Do not enable the `debug` feature in release builds.");

use bevy::app::AppExit;
use clap::Parser;

use crate::app::{Game, config::AppConfig, error_handler::ExitHandler};

mod app;

pub const SAVE_DEFAULT_CONFIG_WHEN_MISSING: bool = false;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Emulate a mobile device resolution.
    #[arg(long, value_enum)]
    mobile_resolution: Option<app::MobileResolutionTest>,
}

fn main() -> AppExit {
    #[cfg(target_arch = "wasm32")]
    {
        let exit_code = Game::run(AppConfig::default(), None);
        ExitHandler::handle_exit_code(exit_code)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let args = Args::parse();

        if let Err(e) = Game::create_project_dirs_if_missing() {
            use crate::app::error_handler::{AppError, ErrorHandler};

            ErrorHandler::handle_error(AppError::CouldNotCreateProjectDirs(e));

            return AppExit::error();
        }

        let config = AppConfig::autoload().unwrap_or_else(|| {
            let default_config = AppConfig::default();

            if SAVE_DEFAULT_CONFIG_WHEN_MISSING {
                eprintln!(
                    "No configuration file found. Using default configuration and saving it to the project directory."
                );
                if let Err(e) = default_config.save_in_project_dir() {
                    use crate::app::error_handler::{AppError, ErrorHandler};

                    ErrorHandler::handle_error(AppError::CouldNotSaveDefaultConfig(e));
                }
            } else {
                eprintln!("No configuration file found. Using default configuration.");
            }

            default_config
        });

        let exit_code = Game::run(config, args.mobile_resolution);

        ExitHandler::handle_exit_code(exit_code)
    }
}
