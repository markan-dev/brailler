function translate(char) {
	return (tokens) => {
		const outputTokens = tokens.map((t) => new Token(t.type, char, true));

		for (const [input, output] of zip(tokens, outputTokens)) {
			input.setHover(output);
		}

		return outputTokens;
	};
}

const translateLiterary = translate("l");
const translateMathematical = translate("m");
const translateChemical = translate("c");
