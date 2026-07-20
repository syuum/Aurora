pub mod schema;
pub mod store;

pub use schema::{DockState, SavedWindow, WorkspaceSnapshot};
pub use store::WorkspaceStore;