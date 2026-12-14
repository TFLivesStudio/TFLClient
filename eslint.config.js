import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import globals from 'globals';
import prettier from 'eslint-config-prettier';
import { defineConfig } from 'eslint/config';

export default defineConfig(
	{
		ignores: [
			'build/**',
			'dist/**',
			'target/**',
			'src-tauri/target/**',
			'node_modules/**',
			'docs/**',
			'artifacts/**'
		]
	},
	js.configs.recommended,
	...tseslint.configs.recommended,
	{
		languageOptions: { globals: { ...globals.browser, ...globals.node } },
		rules: { 'no-undef': 'off' }
	},
	prettier
);
