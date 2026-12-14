import { validLanguageMessage, type LanguageMessage } from './language.ts';
import { coreRows } from './translations/core.ts';
import { detailRows } from './translations/details.ts';
import { workflowRows } from './translations/workflows.ts';
import { extraRows } from './translations/extra.ts';
import { advancedRows } from './translations/advanced.ts';
export const translatedLocales = [
	'pt-BR',
	'de-DE',
	'ru-RU',
	'hi-IN',
	'ja-JP',
	'fr-FR',
	'tr-TR',
	'ko-KR'
] as const;
const translations = new Map<string, readonly string[]>();
// A malformed entry must never prevent the launcher from opening.
export const translationIssues: string[] = [];
for (const line of (
	coreRows +
	'\n' +
	detailRows +
	'\n' +
	workflowRows +
	'\n' +
	extraRows +
	'\n' +
	advancedRows
).split('\n')) {
	if (!line.trim()) continue;
	const [encoded, ...values] = line.split('|');
	const source = encoded.replaceAll('↵', '\n');
	if (
		values.length !== translatedLocales.length ||
		values.some((v) => !validLanguageMessage(v, source))
	) {
		translationIssues.push('Invalid built-in translation: ' + source);
		continue;
	}
	if (translations.has(source)) {
		translationIssues.push('Duplicate built-in translation: ' + source);
		continue;
	}
	translations.set(source, values);
}
export function builtinMessage(locale: string, source: string): LanguageMessage | undefined {
	const i = translatedLocales.findIndex((x) => x === locale);
	return i < 0 ? undefined : translations.get(source)?.[i];
}
export function translationCoverage(sources: readonly string[]) {
	return Object.fromEntries(
		translatedLocales.map((l) => [
			l,
			sources.filter((s) => builtinMessage(l, s) !== undefined).length
		])
	);
}
