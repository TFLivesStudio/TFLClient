import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { builtinLanguages } from '../../src/lib/i18n/builtins.ts';
import {
	builtinMessage,
	translationCoverage,
	translationIssues,
	translatedLocales
} from '../../src/lib/i18n/builtinMessages.ts';
import {
	canonicalLocale,
	formatLanguageMessage,
	validLanguageMessage,
	BUILTIN_LOCALES
} from '../../src/lib/i18n/language.ts';
const catalog = JSON.parse(
	await readFile(new URL('../../src/lib/i18n/catalog.v1.json', import.meta.url), 'utf8')
);
test('ten native languages, representative flags, unchanged Spanish preference ID', async () => {
	assert.equal(builtinLanguages.length, 10);
	assert.deepEqual(
		builtinLanguages.map((x) => x.locale),
		[...BUILTIN_LOCALES]
	);
	assert.deepEqual(
		builtinLanguages.map((x) => x.flag),
		['us', 'es', 'br', 'de', 'ru', 'in', 'jp', 'fr', 'tr', 'kr'].map((x) => '/flags/' + x + '.svg')
	);
	for (const item of builtinLanguages) {
		assert.equal(canonicalLocale(item.locale), item.locale);
		assert.match(
			await readFile(new URL('../../static' + item.flag, import.meta.url), 'utf8'),
			/<svg\b/
		);
		assert.ok(!/international|internacional/i.test(item.name));
	}
});
test('each new language has validated strings, interpolations and a safe fallback', () => {
	assert.deepEqual(translationIssues, []);
	const sources = Object.values(catalog.messages).map((x) => x.source);
	const coverage = translationCoverage(sources);
	for (const locale of translatedLocales) {
		assert.ok(coverage[locale] >= 1178, locale + ': ' + coverage[locale]);
		assert.notEqual(builtinMessage(locale, 'Settings'), undefined);
		for (const source of sources) {
			const value = builtinMessage(locale, source);
			if (value !== undefined)
				assert.ok(validLanguageMessage(value, source), locale + ': ' + source);
		}
		const msg = builtinMessage(locale, 'Install {{name}}');
		if (msg !== undefined)
			assert.ok(formatLanguageMessage(msg, locale, { name: 'TFLClient' }).includes('TFLClient'));
		assert.equal(builtinMessage(locale, 'Untranslated test fixture 8391'), undefined);
	}
	console.log('Catalog coverage:', coverage, 'of', sources.length);
});
