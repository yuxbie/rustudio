//! Offline stand-ins for the removed online-places layer: the types the
//! Start Page and settings code still name, with no network behind them.
use std::sync::Arc;

use rbx_dom_weak::types::Ref;
use rustudio_account::{CloudApi, Endpoints, Experience, PlaceCache, TeamCreateStatus, VersionType};

use crate::app::Editor;

pub type ApiFactory = Arc<dyn Fn() -> Option<CloudApi> + Send + Sync>;

type Listing = Option<Result<Vec<Experience>, String>>;

#[derive(Default)]
pub(crate) struct Paged {
    pub list: Listing,
    pub page: u32,
    pub more: bool,
    pub loading: bool,
    pub refreshing: bool,
}

impl Paged {
    pub fn fresh() -> Paged {
        Paged { list: Some(Ok(Vec::new())), more: true, ..Default::default() }
    }
    pub fn next_page(&mut self) -> Option<u32> {
        if self.loading || !self.more {
            return None;
        }
        self.loading = true;
        Some(self.page)
    }
    pub fn arrived(&mut self, page: u32, r: Result<(Vec<Experience>, bool), String>) {
        if page != self.page {
            return;
        }
        self.loading = false;
        let refreshing = std::mem::take(&mut self.refreshing);
        match r {
            Ok((rows, more)) if refreshing => {
                self.list = Some(Ok(rows));
                self.page = 1;
                self.more = more;
            }
            Err(_) if refreshing => self.more = false,
            Ok((rows, more)) => {
                if let Some(Ok(list)) = &mut self.list {
                    list.extend(rows);
                }
                self.page += 1;
                self.more = more;
            }
            Err(e) => {
                self.list = Some(Err(e));
                self.more = false;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerTab {
    Recent,
    Mine,
    Groups,
    Shared,
}

pub struct LiveActivity {
    pub joined: bool,
    pub unsynced: usize,
}

pub struct CloudUi {
    pub open: bool,
    pub live_collaborators_open: bool,
    pub collaborator_labels: Vec<(glam::Vec3, String)>,
    pub settings_open: bool,
    pub tab: PickerTab,
    pub cache: PlaceCache,
    pub endpoints: Endpoints,
    pub url_input: String,
    pub url_error: Option<String>,
    pub open_error: Option<String>,
    pub status: Option<(u64, TeamCreateStatus)>,
    pub confirm_copy_save: Option<VersionType>,
}

impl CloudUi {
    pub fn new() -> Self {
        CloudUi {
            open: false,
            live_collaborators_open: false,
            collaborator_labels: Vec::new(),
            settings_open: false,
            tab: PickerTab::Recent,
            cache: PlaceCache::default(),
            endpoints: Endpoints::default(),
            url_input: String::new(),
            url_error: None,
            open_error: None,
            status: None,
            confirm_copy_save: None,
        }
    }
    pub fn busy(&self) -> bool {
        false
    }
    pub(crate) fn factory(&self, client: Option<rustudio_core::assets::SharedClient>) -> ApiFactory {
        let ep = self.endpoints.clone();
        Arc::new(move || {
            let session = {
                let g = client.as_ref()?.lock().ok()?;
                g.as_ref()?.session.downloader()
            };
            Some(CloudApi::new(session, ep.clone(), None))
        })
    }
    pub fn refresh(&mut self, _client: Option<rustudio_core::assets::SharedClient>, _tab: PickerTab) {}
    pub fn forget_lists(&mut self) {}
}

impl Editor {
    pub(crate) fn reset_cloud_save_dialogs(&mut self) {}
    pub fn perform_open_cloud(&mut self, _place: u64, _version: Option<u64>, _as_copy: bool) {}
    pub fn open_cloud(&mut self, _place: u64, _version: Option<u64>, _as_copy: bool) {}
    pub fn place_loading(&self) -> bool {
        false
    }
    pub fn live_session_open(&self) -> bool {
        false
    }
    pub fn cloud_poll(&mut self, _ctx: &egui::Context) {}
    pub fn live_team_create_place(&self) -> Option<u64> {
        None
    }
    pub fn live_team_create_ids(&self) -> Option<(u64, u64)> {
        None
    }
    pub fn discard_live_draft(&mut self, _r: Ref) {}
    pub fn live_draft_toolbar(&mut self, _ui: &mut egui::Ui, _r: Ref) {}
    pub fn live_script_has_draft(&self, _r: Ref) -> Option<bool> {
        None
    }
    pub fn defer_play_until_loaded(&mut self, _mode: rustudio_engine::runtime::RunMode) -> bool {
        false
    }
    pub fn open_roblox_destination(&mut self, _vt: VersionType) {}
    pub fn save_cloud(&mut self, _vt: VersionType, _overwrite: bool) {}
    pub fn toolbox_drag_in_live(&self) -> bool {
        false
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
    pub fn mcp_top_button(&mut self, _ui: &mut egui::Ui) {}
}
