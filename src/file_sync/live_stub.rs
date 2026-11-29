//! Inert stand-ins for the removed live-collaboration source; File Sync's
//! live branches never run. Delete together with those branches.
use rbx_dom_weak::types::Ref;

use crate::app::Editor;

pub struct LiveActivity {
    pub joined: bool,
    pub unsynced: usize,
}

impl Editor {
    pub(crate) fn live_team_create_place(&self) -> Option<u64> {
        None
    }
    pub(crate) fn mcp_live_activity(&self) -> Option<LiveActivity> {
        None
    }
    pub(crate) fn live_unsynced_since(&self, _since: usize) -> Option<(usize, Vec<(Option<Ref>, Option<String>)>)> {
        None
    }
    pub(crate) fn live_commit_replacing(&mut self, _r: Ref) -> Result<String, String> {
        Err("no live session".into())
    }
    pub(crate) fn discard_live_draft(&mut self, _r: Ref) {}
}
