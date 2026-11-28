//! The Play side of play-testing teleports (rustudio_engine::play_teleport):
//! takes a server's TeleportAsync request, loads the destination place and
//! hands it to the host, which ends this Play session and starts one on it.
//!
//! Studio 0.748 (measured 2026-11-21): the open place plays its edit
//! DataModel, unsaved edits included; another place of the experience plays
//! its latest saved version. The old server's player leaves (PlayerRemoving,
//! BindToClose) about half a second after the client's OnTeleport events.
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use rustudio_core::doc::Document;
use rustudio_core::log::Level;
use rustudio_engine::play_teleport::{self, Arrival, Request};

use crate::game::Game;

/// A loaded destination for the next Play session.
pub struct Teleport {
    pub doc: Document,
    pub place_id: u64,
    pub universe_id: u64,
    pub arrival: Arrival,
}

/// A destination being loaded.
pub struct TeleportJob {
    req: Request,
    asked: Instant,
    rx: Receiver<Result<Document, String>>,
}

/// The client hears OnTeleport (RequestedFromServer, InProgress) before
/// its server goes (Studio: ~0.5 s).
const LEAVE_AFTER: Duration = Duration::from_millis(500);

impl Game {
    /// Call once per Play frame on the thread that owns the session. True
    /// when the destination is ready in `teleport_to`: the host then stops
    /// this session and starts Play again (`start_play` plays that place).
    pub fn poll_teleport(&mut self) -> bool {
        if self.play.is_none() {
            if self.teleport_job.take().is_some() {
                play_teleport::set_in_flight(false);
            }
            return false;
        }
        if self.teleport_job.is_none() {
            let Some(req) = play_teleport::take_request() else { return false };
            play_teleport::set_in_flight(true);
            let rx = self.load_destination(&req);
            self.teleport_job = Some(TeleportJob { req, asked: Instant::now(), rx });
        }
        let job = self.teleport_job.as_ref().expect("teleport job");
        if job.asked.elapsed() < LEAVE_AFTER {
            return false;
        }
        let result = match job.rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("the download stopped".into()),
        };
        let job = self.teleport_job.take().expect("teleport job");
        match result {
            Ok(doc) => {
                self.info(format!("Teleporting to {} (place {})", doc.title, job.req.place_id));
                self.teleport_to = Some(Teleport {
                    doc,
                    place_id: job.req.place_id,
                    universe_id: job.req.universe_id,
                    arrival: Arrival::of(&job.req),
                });
                true
            }
            Err(e) => {
                play_teleport::set_in_flight(false);
                self.push_log(Level::Error, format!("Teleport to place {} failed: {e}", job.req.place_id));
                false
            }
        }
    }

    /// The open place (its edit DataModel), else the place's latest saved
    /// version from Roblox with the signed-in session.
    fn load_destination(&mut self, req: &Request) -> Receiver<Result<Document, String>> {
        let (tx, rx) = mpsc::channel();
        let open = self.play_saved_doc();
        let is_open = |_: &&Document| self.play_origin.is_some_and(|(_, p)| p == req.place_id);
        if let Some(saved) = open.filter(is_open) {
            let _ = tx.send(Ok(play_copy(saved)));
        } else {
            let _ = tx.send(Err(format!("place {} is not available offline", req.place_id)));
        }
        rx
    }
}

/// A Play-only copy of the edit document (as threaded Play seeds its worker).
fn play_copy(d: &Document) -> Document {
    let mut c = Document::from_play_dom(d.dom.clone(), d.title.clone());
    c.kind = d.kind;
    c.path.clone_from(&d.path);
    c
}
