/** @type {import("prettier").Config} */
const config = {
	useTabs: true,
	singleQuote: true,
	trailingComma: 'none',
	printWidth: 100,
	// Honor Git's platform checkout endings without rewriting archived bytes.
	endOfLine: 'auto'
};

export default config;
