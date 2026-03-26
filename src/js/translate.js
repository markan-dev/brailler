const BRAILLE_TRANSLATORS = Object.freeze({
	[BrailleNotation.LITERARY]: translate,
	[BrailleNotation.CHEMICAL]: translate,
	[BrailleNotation.MATHEMATICAL]: translate,
});

function translate(tokens) {
	const outputTokens = tokens.map((t) => t.clone());

	for (const [input, output] of zip(tokens, outputTokens)) {
		input.setHover(output);
	}

	return outputTokens;
}
