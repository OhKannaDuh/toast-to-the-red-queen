use std::fmt;

use bevy::app::AppExit;

pub enum AppError {
    Bevy(std::num::NonZeroU8),
    #[cfg(not(target_arch = "wasm32"))]
    CouldNotCreateProjectDirs(std::io::Error),
    #[cfg(not(target_arch = "wasm32"))]
    CouldNotSaveDefaultConfig(std::io::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bevy(code) => write!(f, "Application exited with error code: {code}"),
            #[cfg(not(target_arch = "wasm32"))]
            Self::CouldNotCreateProjectDirs(e) => {
                write!(f, "Failed to create project directories: {e}")
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::CouldNotSaveDefaultConfig(e) => {
                write!(f, "Failed to save default configuration: {e}")
            }
        }
    }
}

pub struct ErrorHandler;
impl ErrorHandler {
    pub fn handle_error(error: AppError) {
        eprintln!("{error}");
    }
}

pub struct ExitHandler;
impl ExitHandler {
    pub fn handle_exit_code(exit_code: AppExit) -> AppExit {
        if let AppExit::Error(code) = exit_code {
            ErrorHandler::handle_error(AppError::Bevy(code));
        }

        exit_code
    }
}
