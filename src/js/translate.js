const BRAILLE_TRANSLATORS = Object.freeze({
	[BrailleNotation.LITERARY]: translate("l"),
	[BrailleNotation.CHEMICAL]: translate("c"),
	[BrailleNotation.MATHEMATICAL]: translate("m"),
});

function translate(char) {
	return (tokens) => {
		const outputTokens = tokens.map((t) => new Token(t.type, char));

		for (const [input, output] of zip(tokens, outputTokens)) {
			input.setHover(output);
		}

		return outputTokens;
	};
}
