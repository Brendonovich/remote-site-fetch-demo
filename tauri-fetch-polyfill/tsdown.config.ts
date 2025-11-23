import { defineConfig } from 'tsdown'

export default defineConfig([{
	entry: "./index.ts",
	noExternal: ["@tauri-apps/plugin-http"],
	format: "iife",
	// minify: true
}])
