//! No remote avatar service exists: every request fails immediately.

type Reply = Result<(u16, String), String>;
type Bytes = Result<Vec<u8>, String>;

const UNAVAILABLE: &str = "not available";

pub fn user_id() -> u64 {
    0
}

pub fn http_error(status: u16) -> String {
    format!("HTTP {status}")
}

pub fn start(_method: &str, _url: String, _body: Option<String>) -> u64 {
    1
}

pub fn poll(_id: u64) -> Option<Reply> {
    Some(Err(UNAVAILABLE.into()))
}

pub fn start_asset(_id: u64, _format: Option<String>) -> u64 {
    1
}

pub fn poll_asset(_job: u64) -> Option<Bytes> {
    Some(Err(UNAVAILABLE.into()))
}
