//! What Project Desk does without a window: projects with their tabs and
//! sessions, profiles and their folders, and starting an approved program with an
//! environment of its own. It knows nothing of Tauri,
//! so every rule here is tested without opening the program.

pub mod account_list;
pub mod accounts;
pub mod appearance;
pub mod environment;
pub mod error;
pub mod helper_costs;
pub mod launch;
pub mod mcp_servers;
pub mod other_model;
pub mod parcel;
pub mod paths;
pub mod places;
pub mod profile;
pub mod programs;
pub mod projects;
pub mod records;
pub mod report;
pub mod sessions;
pub mod start;
pub mod store;
