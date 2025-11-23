import { fetch as tauriFetch } from "@tauri-apps/plugin-http";

const browserFetch = window.fetch;
window.fetch = (input, init) => {
	let isHttp = false;
	if(input instanceof URL) {
		isHttp = input.protocol.startsWith("http");
	} else if (typeof input === "string") {
		isHttp = input.startsWith("http") || input.startsWith("/");
	} else {
		isHttp = input.url.startsWith("http") || input.url.startsWith("/");
	}

	if (isHttp) return tauriFetch(input, init);
	else return browserFetch(input, init);
}
