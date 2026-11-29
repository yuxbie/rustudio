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
