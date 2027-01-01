use serde::{Deserialize, Serialize};

/// What the test client says it sees. Names of variables, never their values; the one
/// exception is the profile variable, whose value is a folder of this program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientReport {
    pub working_folder: String,
    pub working_marker: Option<String>,
    pub profile_variables: Vec<ProfileVariable>,
    /// Every variable of the five families that the client still sees.
    pub family_names: Vec<String>,
    pub started_ms: u128,
    pub ended_ms: u128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileVariable {
    pub name: String,
    pub folder: String,
    pub marker: Option<String>,
}

/// The harmless file that says which folder this is.
pub const MARKER_FILE: &str = "project-desk-marker.txt";
