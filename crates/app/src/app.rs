use address_bar::AddressBar;
use browser_core::{BrowserMessage, BrowserModule};
use framer::Framer;
use iced::widget::{column, container, row, scrollable, text, text_input};
use iced::{Element, Subscription, Task};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;

pub struct App {
    url_input: String,
    status: String,
    vdom_output: String,
    tx_bar: mpsc::Sender<BrowserMessage>,
}

#[derive(Debug, Clone)]
pub enum Message {
    UrlInputChanged(String),
    UrlSubmitted,
    VdomRendered(String),
    LoadFinished { url: String, success: bool },
    Noop,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        // Modul-Kanäle: App → Adressleiste → Framer → App
        let (tx_bar, rx_bar) = mpsc::channel::<BrowserMessage>(32);
        let (tx_framer, rx_framer) = mpsc::channel::<BrowserMessage>(32);
        let (tx_app, rx_app) = mpsc::channel::<BrowserMessage>(32);

        // Adressleiste als Hintergrund-Task starten (im iced/tokio-Kontext)
        let bar_task = Task::perform(
            async move {
                AddressBar.run(rx_bar, tx_framer).await;
            },
            |_| Message::Noop,
        )
        .discard();

        // Framer als Hintergrund-Task starten
        let framer_task = Task::perform(
            async move {
                Framer::new().run(rx_framer, tx_app).await;
            },
            |_| Message::Noop,
        )
        .discard();

        // Antworten der Module als Message-Stream in die GUI pumpen
        let incoming = ReceiverStream::new(rx_app).filter_map(|msg| {
            match msg {
                BrowserMessage::VdomRendered { content } => Some(Message::VdomRendered(content)),
                BrowserMessage::LoadFinished { url, success } => {
                    Some(Message::LoadFinished { url, success })
                }
                _ => None,
            }
        });

        let app = Self {
            url_input: String::new(),
            status: "Bereit".to_string(),
            vdom_output: "Noch keine Seite geladen.".to_string(),
            tx_bar,
        };

        (app, Task::batch([Task::stream(incoming), bar_task, framer_task]))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UrlInputChanged(value) => {
                self.url_input = value;
                Task::none()
            }
            Message::UrlSubmitted => {
                let url = self.url_input.clone();
                if url.is_empty() {
                    return Task::none();
                }
                self.status = format!("Lade {}...", url);
                self.vdom_output = String::new();

                let tx = self.tx_bar.clone();
                Task::perform(
                    async move {
                        let _ = tx.send(BrowserMessage::Navigate { url }).await;
                    },
                    |_| Message::Noop,
                )
                .discard()
            }
            Message::VdomRendered(content) => {
                self.vdom_output = content;
                Task::none()
            }
            Message::LoadFinished { url, success } => {
                self.status = if success {
                    format!("Geladen: {}", url)
                } else {
                    format!("Fehler beim Laden: {}", url)
                };
                Task::none()
            }
            Message::Noop => Task::none(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let addr_bar = row![
            text_input("URL eingeben...", &self.url_input)
                .on_input(Message::UrlInputChanged)
                .on_submit(Message::UrlSubmitted),
        ]
        .spacing(10);

        let status = text(&self.status);
        let content = scrollable(
            text(&self.vdom_output).font(iced::Font::MONOSPACE),
        )
        .height(iced::Length::Fill);

        container(column![addr_bar, status, content].spacing(10))
            .padding(20)
            .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::none()
    }
}
