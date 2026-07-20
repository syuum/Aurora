metadata = {
  id = "com.aurora.hello",
  name = "Hello Plugin",
  version = "0.1.0",
}

function on_load()
  aurora.log("hello plugin loaded")
  aurora.notify("Aurora", "Hello plugin is now active")
end

function on_event(event_json)
  -- event_json は Event enum を JSON 文字列化したもの
  aurora.log("received event: " .. event_json)
end

function on_unload()
  aurora.log("hello plugin unloading")
end