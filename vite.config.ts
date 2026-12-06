import { svelte } from '@sveltejs/vite-plugin-svelte';
import react from '@vitejs/plugin-react';
import tailwind from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import { readFileSync } from 'node:fs';

const pkg = JSON.parse(readFileSync('./package.json', 'utf-8'));
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
	plugins: [
		react(),
		tailwind(),
		svelte({
			compilerOptions: {
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			}
		})
	],

	publicDir: 'static',
	build: { outDir: 'build', target: ['chrome105', 'safari16', 'firefox105'] },
	define: {
		__APP_VERSION__: JSON.stringify(pkg.version)
	},

	// Tailored for Tauri dev/build — see https://v2.tauri.app/start/frontend/sveltekit/
	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
		host: host || false,
		hmr: host
			? {
					protocol: 'ws',
					host,
					port: 1421
				}
			: undefined,
		watch: {
			// Cargo's workspace target is at the repository root. Watching its
			// running .exe build scripts can terminate Vite with EBUSY on Windows.
			ignored: ['**/src-tauri/**', '**/target/**']
		}
	},

	resolve: {
		alias: {
			$lib: fileURLToPath(new URL('./src/lib', import.meta.url)),
			'@static': fileURLToPath(new URL('./static', import.meta.url))
		}
	}
});
