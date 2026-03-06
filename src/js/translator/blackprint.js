function blackprintTranslator(tokens) {
	return tokens.map(
		(t) =>
			new Token(t.type, t.value.split("").map(brailleCharFromLetter).join("")),
	);
}
