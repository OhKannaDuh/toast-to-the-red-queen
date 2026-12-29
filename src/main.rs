use bevy::app::{App, AppExit};
use clap::Parser;

mod app;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// Emulate a mobile device resolution.
    #[arg(long, value_enum)]
    mobile_resolution: Option<app::MobileResolutionTest>,
}

fn main() -> AppExit {
    let args = Args::parse();

    let plugins = match args.mobile_resolution {
        Some(resolution) => app::Plugins::new(Some(resolution)),
        None => app::Plugins::default(),
    };

    App::new().add_plugins(plugins).run()
}
