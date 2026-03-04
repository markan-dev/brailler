function normalTranslator(tokens) {
	return tokens.map(
		(t) => new Token(t.type, t.value.split("").map(charToBraille).join("")),
	);
}

function charToBraille(c) {
	if (c in CONFIG.letters) {
		return String.fromCharCode(BRAILLE_ASCII_POSITION + CONFIG.letters[c]);
	}
	return c;
}
