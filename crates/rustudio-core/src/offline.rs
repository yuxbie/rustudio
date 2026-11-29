//! Offline stand-ins for the removed online-services layer: error and
//! download types the asset loader still names, with no network behind them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl Error {
    pub fn new(msg: impl Into<String>) -> Self {
        Error(msg.into())
    }
    pub fn describe(&self) -> String {
        self.0.clone()
    }
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error(s)
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Error(s.into())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum AssetDownloadError {
    Transient { status: u16, retry_after: Option<ureq::http::HeaderValue>, error: Error },
    Refused(Error),
    Other(Error),
}

impl std::fmt::Display for AssetDownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Transient { error, .. } | Self::Refused(error) | Self::Other(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for AssetDownloadError {}

impl From<Error> for AssetDownloadError {
    fn from(error: Error) -> Self {
        Self::Other(error)
    }
}

impl From<AssetDownloadError> for Error {
    fn from(error: AssetDownloadError) -> Self {
        match error {
            AssetDownloadError::Transient { error, .. }
            | AssetDownloadError::Refused(error)
            | AssetDownloadError::Other(error) => error,
        }
    }
}

pub(crate) fn unavailable() -> Error {
    Error::new("remote assets are not available")
}

pub fn public_asset_typed(_asset_id: u64) -> std::result::Result<Vec<u8>, AssetDownloadError> {
    Err(AssetDownloadError::Other(unavailable()))
}

pub fn public_asset(_asset_id: u64) -> Result<Vec<u8>> {
    Err(unavailable())
}

pub fn agent() -> ureq::Agent {
    static AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(std::time::Duration::from_secs(10)))
            .timeout_recv_response(Some(std::time::Duration::from_secs(60)))
            .user_agent(concat!("rustudio/", env!("CARGO_PKG_VERSION")))
            .build();
        ureq::Agent::from(config)
    });
    AGENT.clone()
}

#[derive(Clone, Default)]
pub struct Session;

pub type Downloader = Session;

impl Session {
    pub fn downloader(&self) -> Downloader {
        Session
    }
    pub fn download_asset_typed(&self, _id: u64, _version: Option<u64>) -> std::result::Result<Vec<u8>, AssetDownloadError> {
        Err(AssetDownloadError::Other(unavailable()))
    }
    pub fn get(&self, _url: &str) -> Result<(u16, String)> {
        Err(unavailable())
    }
    pub fn post_csrf(&self, _url: &str, _content_type: &str, _body: &[u8]) -> Result<(u16, String)> {
        Err(unavailable())
    }
    pub fn fetch_bytes(&self, _url: &str, _auth: bool) -> Result<(u16, Vec<u8>)> {
        Err(unavailable())
    }
}

#[derive(Default)]
pub struct AccountConfig;

impl AccountConfig {
    pub fn load() -> Result<Self> {
        Ok(AccountConfig)
    }
}

/// A signed-in client; this engine has no accounts, so none is ever built.
#[derive(Clone, Default)]
pub struct Client {
    pub session: Session,
}

impl Client {
    pub fn open(_config: AccountConfig) -> Result<Client> {
        Err(unavailable())
    }
    pub fn user_id(&self) -> u64 {
        0
    }
    pub fn avatar_json(&self) -> Result<serde_json::Value> {
        Err(unavailable())
    }
    pub fn download_asset(&self, _id: u64, _version: Option<u64>) -> Result<Vec<u8>> {
        Err(unavailable())
    }
}

pub mod session {
    use std::sync::atomic::{AtomicU64, Ordering};

    pub static PLACE_CONTEXT: AtomicU64 = AtomicU64::new(0);

    pub fn set_place_context(place: u64) {
        PLACE_CONTEXT.store(place, Ordering::Relaxed);
    }

    pub fn session_agent() -> ureq::Agent {
        super::agent()
    }
}

pub mod assets_cloud {
    use super::{Result, Session};
    use serde_json::Value;

    pub enum Read {
        CaptureStatus { token: String, server: bool },
        Bundle(u64),
        Latest(u64),
        AudioSearch(Value),
        AudioMetadata(Vec<u64>),
        Package(u64),
        Free { decals: bool, keyword: String, page: i32 },
        Places { universe: u64, cursor: String },
    }

    impl Read {
        pub fn fetch(&self, _session: &Session) -> Result<Value> {
            Err(super::unavailable())
        }
    }
}

pub mod data {
    use super::{Result, Session};

    #[derive(Clone, Copy)]
    pub struct Context {
        pub place: u64,
        pub universe: u64,
        pub players: usize,
    }

    #[derive(Clone, Debug, serde::Deserialize)]
    pub struct Request(serde_json::Value);

    impl Request {
        pub fn execute(&self, _session: &Session, _context: Context) -> Result<serde_json::Value> {
            Err(super::unavailable())
        }
    }

    pub mod messaging {
        use super::{Context, Result, Session};

        pub struct Connection;

        impl Connection {
            pub fn connect(_session: &Session, _context: Context) -> Result<Connection> {
                Err(super::super::unavailable())
            }
            pub fn timeout(&mut self, _d: std::time::Duration) {}
            pub fn keepalive(&mut self) -> Result<()> {
                Ok(())
            }
            pub fn invoke(&mut self, _target: &str, _args: serde_json::Value) -> Result<String> {
                Err(super::super::unavailable())
            }
            pub fn read(&mut self) -> Result<Vec<serde_json::Value>> {
                Ok(Vec::new())
            }
        }
    }
}

pub mod characters {
    use super::{Error, Result};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Thumb {
        User,
        Outfit,
        Asset,
    }

    pub fn thumbnails(_kind: Thumb, _ids: &[u64]) -> Result<Vec<(u64, Vec<u8>)>> {
        Err(Error::new("thumbnails are not available"))
    }

    pub fn game_start_info(_universe_id: u64) -> Result<serde_json::Value> {
        Err(Error::new("not available"))
    }
}

pub mod avatar {
    use serde::Serialize;


#[derive(Debug, Clone, Serialize)]
pub struct WornAsset {
    pub id: u64,
    pub name: String,
    /// Enum.AssetType value (e.g. 11 Shirt, 12 Pants, 8 Hat).
    pub type_id: u32,
    pub type_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AvatarInfo {
    pub user_id: u64,
    /// playerAvatarType: R15 (3) or R6 (1).
    pub r15: bool,
    pub height: f32,
    pub width: f32,
    pub depth: f32,
    pub head: f32,
    /// BodyProportionScale and BodyTypeScale (0 = Classic proportions).
    pub proportion: f32,
    pub body_type: f32,
    /// head, torso, left arm, right arm, left leg, right leg (RGB).
    pub colors: [[u8; 3]; 6],
    pub assets: Vec<WornAsset>,
}

fn hex(v: Option<&serde_json::Value>) -> Option<[u8; 3]> {
    let s = v?.as_str()?.trim_start_matches('#');
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// Enum.AssetType (value, name) of an avatar-fetch animationAssetIds key.
fn animation_type(slot: &str) -> Option<(u32, &'static str)> {
    Some(match slot {
        "climb" => (48, "ClimbAnimation"),
        "fall" => (50, "FallAnimation"),
        "idle" => (51, "IdleAnimation"),
        "jump" => (52, "JumpAnimation"),
        "run" => (53, "RunAnimation"),
        "swim" => (54, "SwimAnimation"),
        "walk" => (55, "WalkAnimation"),
        "mood" => (78, "MoodAnimation"),
        _ => return None,
    })
}

/// Parses the v2 avatar JSON (also accepts the older v1 field names).
pub fn parse_avatar(user_id: u64, v: &serde_json::Value) -> AvatarInfo {
    // Studio's avatar-fetch reply names the rig Roblox resolved for the
    // place as resolvedAvatarType ("R6" / "R15"; AvatarFetchParser::parseUseR15
    //); the other avatar endpoints say playerAvatarType.
    let r15 = match v
        .get("resolvedAvatarType")
        .or_else(|| v.get("playerAvatarType"))
    {
        Some(serde_json::Value::Number(n)) => n.as_u64() != Some(1),
        Some(serde_json::Value::String(s)) => s != "R6",
        _ => true,
    };
    let scale = |k: &str| {
        v.pointer(&format!("/scales/{k}"))
            .and_then(|x| x.as_f64())
            .unwrap_or(1.0) as f32
    };
    let c = v.get("bodyColor3s").or_else(|| v.get("bodyColors"));
    let col = |k3: &str, k: &str| {
        hex(c.and_then(|c| c.get(k3).or_else(|| c.get(k)))).unwrap_or([163, 162, 165])
    };
    let colors = [
        col("headColor3", "headColor"),
        col("torsoColor3", "torsoColor"),
        col("leftArmColor3", "leftArmColor"),
        col("rightArmColor3", "rightArmColor"),
        col("leftLegColor3", "leftLegColor"),
        col("rightLegColor3", "rightLegColor"),
    ];
    // avatar-fetch lists worn items as assetAndAssetTypeIds (ids only).
    let fetched: Vec<WornAsset> = v
        .get("assetAndAssetTypeIds")
        .and_then(|a| a.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    Some(WornAsset {
                        id: a.get("assetId")?.as_u64()?,
                        name: String::new(),
                        type_id: a.get("assetTypeId").and_then(|i| i.as_u64()).unwrap_or(0) as u32,
                        type_name: String::new(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    // …and the worn animation packages apart, as animationAssetIds
    // ({"idle": id, "walk": id, …}); some (mood) are in both lists.
    let mut fetched = fetched;
    if let Some(map) = v.get("animationAssetIds").and_then(|m| m.as_object()) {
        for (slot, id) in map {
            let Some(id) = id.as_u64().filter(|i| *i != 0) else { continue };
            if fetched.iter().any(|a| a.id == id) {
                continue;
            }
            let Some((type_id, type_name)) = animation_type(slot) else { continue };
            fetched.push(WornAsset {
                id,
                name: String::new(),
                type_id,
                type_name: type_name.to_string(),
            });
        }
    }
    let assets: Vec<WornAsset> = v
        .get("assets")
        .and_then(|a| a.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    Some(WornAsset {
                        id: a.get("id")?.as_u64()?,
                        name: a
                            .get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string(),
                        type_id: a
                            .pointer("/assetType/id")
                            .and_then(|i| i.as_u64())
                            .unwrap_or(0) as u32,
                        type_name: a
                            .pointer("/assetType/name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    AvatarInfo {
        user_id,
        r15,
        height: scale("height"),
        width: scale("width"),
        depth: scale("depth"),
        head: scale("head"),
        proportion: v.pointer("/scales/proportion").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
        body_type: v.pointer("/scales/bodyType").and_then(|x| x.as_f64()).unwrap_or(0.0) as f32,
        colors,
        assets: if assets.is_empty() { fetched } else { assets },
    }
}

/// Studio's avatar request (sub_Studio):

    pub fn avatar_fetch_url(_place_id: u64, _user_id: u64) -> String {
        String::new()
    }
}
