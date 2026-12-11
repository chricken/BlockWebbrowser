pub mod history;
pub mod message;
pub mod module;
pub mod persist;
pub mod view;
pub mod window;

pub use history::HistoryEntry;
pub use persist::{ColorTarget, PersistedState};
pub use message::BrowserMessage;
pub use module::BrowserModule;
pub use view::{ModuleInfo, ViewMode, ALL_VIEW_MODES};
pub use window::{DockEdge, HandleSide, ResizeMode, WindowState};
