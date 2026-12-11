mod app;

use app::App;

fn main() -> iced::Result {
    iced::application("Block Webbrowser", App::update, App::view)
        .subscription(App::subscription)
        .theme(App::theme)
        .run_with(App::new)
}
