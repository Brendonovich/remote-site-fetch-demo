# Tauri Remote Site Fetch Demo

Demonstrates an approach for loading a remote site in a Tauri window,
and allowing `fetch` requests to bypass CORS restrictions by patching `fetch` to use `@tauri-apps/plugin-http` when a `http` request is made.
