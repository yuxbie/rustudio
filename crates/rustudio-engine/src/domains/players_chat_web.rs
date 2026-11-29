//! No remote account, friends or group service exists: every lookup fails.

use serde_json::Value as J;

pub enum Poll {
    Ready(J),
    Pending,
    Failed(String),
}

pub struct Job;

pub fn poll(_key: &str, _job: Job) -> Poll {
    Poll::Failed("not available".into())
}

pub fn groups(_uid: i64) -> Job {
    Job
}

pub fn friend_status(_uid: i64, _other: i64) -> Job {
    Job
}

pub fn friends_online(_uid: i64) -> Job {
    Job
}

pub fn friends(_uid: i64) -> Job {
    Job
}

pub fn user_id_from_name(_name: String) -> Job {
    Job
}

pub fn name_from_user_id(_id: i64) -> Job {
    Job
}

pub fn identity(_uid: i64) -> Job {
    Job
}
