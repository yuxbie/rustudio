//! Studio CSM Test-channel messaging and isolated local-session delivery.
pub const LUA_METHODS: &[(&str, &str)] = &[
    ("PublishAsync", "MessagingService"),
    ("SubscribeAsync", "MessagingService"),
];
pub const SOURCE: &str = r###"
local localMode, create, jsonEncode, isServer, remote = ...
local M=__rs_lua_methods
local channels={}
local function server()
    if not isServer() then error('MessagingService can only be executed by game server',0) end
end
local function topic(t)
    if type(t)~='string' then error('Unable to cast value to string',0) end
    if #t==0 then error('MessagingService: Topic names cannot be empty.',0) end
    if #t>80 then error('MessagingService: Topic names cannot be more than 80 characters.',0) end
end
local function copy(v,seen)
    if type(v)~='table' then return v end
    seen=seen or {};if seen[v] then error('MessagingService:PublishAsync(): Cannot publish message, can only accept valid UTF-8 characters.',0) end
    seen[v]=true;local t={};for k,x in pairs(v)do t[k]=copy(x,seen)end;seen[v]=nil;return t
end
local function channel(t)
    if not channels[t] then channels[t]=create('BindableEvent') end
    return channels[t]
end
local priorSubscribe=M.SubscribeAsync
M.SubscribeAsync=function(self,t,callback)
    if self.ClassName~='MessagingService' then if priorSubscribe then return priorSubscribe(self,t,callback)end;error('Unsupported SubscribeAsync receiver',0)end
    if type(callback)~='function' then error('Unable to cast '..(type(callback)=='number' and 'double' or type(callback))..' to Function',0) end
    server();topic(t);task.wait()
    if not localMode then return remote.subscribe(t,function(message)callback(copy(message))end) end
    return channel(t).Event:Connect(function(message)callback(copy(message))end)
end
local priorPublish=M.PublishAsync
M.PublishAsync=function(self,t,value)
    if self.ClassName~='MessagingService' then if priorPublish then return priorPublish(self,t,value)end;error('Unsupported PublishAsync receiver',0)end
    server();topic(t)
    local bytes
    if type(value)=='string' then
        if not utf8.len(value) then error('MessagingService:PublishAsync(): Cannot publish message, can only accept valid UTF-8 characters.',0)end
        bytes=value
    else
        local ok,result=pcall(jsonEncode,value)
        if not ok then error('MessagingService:PublishAsync(): Cannot publish message, can only accept valid UTF-8 characters.',0)end
        bytes=result
    end
    if #bytes>1024 then error('MessagingService:PublishAsync(): Cannot publish, data exceeded 1kb',0)end
    local value=copy(value);task.wait()
    if not localMode then return remote.publish(t,value) end
    if channels[t] then channels[t]:Fire({Data=value,Sent=os.time()})end
end
"###;
#[cfg(test)]
mod tests {
    use super::*;
    use mlua::{Function, Lua};
    #[test]
    fn local_messaging_validation_delivery_disconnect() {
        let lua = Lua::new();
        lua.load(r#"
__rs_lua_methods={}; task={wait=function()end};server=true
function create()
 local event={listeners={}}
 event.Event={Connect=function(_,fn)local c={Connected=true};function c:Disconnect()self.Connected=false end;table.insert(event.listeners,{fn=fn,c=c});return c end}
 function event:Fire(v)for _,r in self.listeners do if r.c.Connected then r.fn(v)end end end
 return event
end
function encode(v)if type(v)=='function' then error('invalid')end;return '{}'end
function isServer()return server end
service={ClassName='MessagingService'};setmetatable(service,{__index=__rs_lua_methods})
"#).exec().unwrap();
        lua.load(SOURCE)
            .call::<()>((
                true,
                lua.globals().get::<Function>("create").unwrap(),
                lua.globals().get::<Function>("encode").unwrap(),
                lua.globals().get::<Function>("isServer").unwrap(),
            ))
            .unwrap();
        lua.load(r#"
local hits=0;local c=service:SubscribeAsync('x',function(m)assert(m.Data.a==2 and type(m.Sent)=='number');m.Data.a=9;hits+=1 end)
local c2=service:SubscribeAsync('x',function(m)assert(m.Data.a==2);hits+=1 end)
local data={a=2};service:PublishAsync('x',data);assert(hits==2 and data.a==2)
c:Disconnect();assert(not c.Connected);service:PublishAsync('x',data);assert(hits==3)
c2:Disconnect();service:PublishAsync('x',data);assert(hits==3)
service:PublishAsync('no-listeners',string.rep('a',1024))
for _,v in {string.rep('a',1025),string.char(255),function()end}do assert(not pcall(service.PublishAsync,service,'x',v))end
local ok,e=pcall(service.SubscribeAsync,service,'',function()end);assert(not ok and e=='MessagingService: Topic names cannot be empty.')
server=false;local ok,e=pcall(service.PublishAsync,service,'x','a');assert(not ok and e=='MessagingService can only be executed by game server')
"#).exec().unwrap();
    }
}
