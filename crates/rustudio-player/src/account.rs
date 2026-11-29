//! Placeholder for the removed account layer: no sign-in and no remote profile.

use rustudio_core::log::Level;

#[derive(Debug, Clone, PartialEq)]
pub enum SessionState {
    Checking(Option<String>),
    SignedIn(String),
    SignedOut(String),
}

pub struct Account {
    pub open: bool,
    pub adding: bool,
    pub state: SessionState,
}

impl Account {
    pub fn new() -> Self {
        Account { open: false, adding: false, state: SessionState::SignedOut("local".into()) }
    }
    pub fn busy(&self) -> bool {
        false
    }
    pub fn avatar(&self) -> Option<&rustudio_engine::avatar::AvatarLook> {
        None
    }
    pub fn shared_client(&self) -> Option<rustudio_core::assets::SharedClient> {
        None
    }
    pub fn load_avatar(&mut self) {}
    pub fn user_id(&self) -> Option<u64> {
        None
    }
    pub fn names(&self) -> Option<(String, String)> {
        None
    }
    pub fn settle_for_play(&mut self, _max: std::time::Duration, _avatar: bool) -> Vec<(Level, String)> {
        Vec::new()
    }
    pub fn signed_in(&self) -> bool {
        false
    }
    pub fn status_short(&self) -> String {
        "Local".into()
    }
    pub fn poll(&mut self) -> Vec<(Level, String)> {
        Vec::new()
    }
    pub fn restore(&mut self) {}
    pub fn play_copy(&self) -> Account {
        Account::new()
    }
    pub fn take_changed(&mut self) -> bool {
        false
    }
}

impl Default for Account {
    fn default() -> Self {
        Account::new()
    }
}
