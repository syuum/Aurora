const metadata = {
  id: "com.aurora.weather",
  name: "Weather Widget",
  version: "0.1.0",
};

function on_load() {
  aurora.log("weather plugin loaded");
  aurora.notify("Weather", "Weather plugin is now active");
}

function on_event(eventJson) {
  aurora.log("received event: " + eventJson);
}

function on_unload() {
  aurora.log("weather plugin unloading");
}