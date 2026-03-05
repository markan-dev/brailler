function normalTranslator(tokens) {
	return tokens.map(
		(t) => new Token(t.type, t.value.split("").map(charToBraille).join("")),
	);
}

function charToBraille(c) {
	if (c in BRAILLE_CHAR_OFFSETS) {
		return brailleCharFromOffset(BRAILLE_CHAR_OFFSETS[c]);
	}
	return c;
}
