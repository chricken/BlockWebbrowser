mod app;

fn main() -> iced::Result {
    iced::application("Block Webbrowser", app::App::update, app::App::view)
        .subscription(app::App::subscription)
        .run_with(app::App::new)
}
