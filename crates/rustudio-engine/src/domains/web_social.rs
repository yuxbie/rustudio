//! Placeholder for the removed online-services domain (no remote services in this engine).
#![allow(unused_imports, unused_variables)]
use crate::runtime::*;
use mlua::{Lua, MultiValue, Value};
use rbx_dom_weak::types::Ref;

pub const LUA_METHODS: &[(&str, &str)] = &[];
pub const METHODS: &[(&str, &str)] = &[];
pub const EVENTS: &[(&str, &str)] = &[];

pub fn is_engine_msg(_args: &[Xfer]) -> bool {
    false
}
pub fn engine_message(_rt: &Runtime, _inst: Ref, _player: Ref, _args: &[Xfer], _map: &dyn Fn(Ref) -> Option<Ref>) {}

pub fn call(_lua: &Lua, _name: &str, _this: Ref, _args: &MultiValue) -> Option<mlua::Result<MultiValue>> {
    None
}
pub fn prop_get(_lua: &Lua, _r: Ref, _class: &str, _key: &str) -> mlua::Result<Option<Value>> {
    Ok(None)
}
pub fn newindex(_lua: &Lua, _r: Ref, _class: &str, _key: &str, _value: &Value) -> mlua::Result<bool> {
    Ok(false)
}
pub fn write_acts(_class: &str, _key: &str) -> bool {
    false
}
pub fn install(_lua: &Lua) -> mlua::Result<()> {
    Ok(())
}
pub fn step(_lua: &Lua, _dt: f64) -> mlua::Result<()> {
    Ok(())
}
