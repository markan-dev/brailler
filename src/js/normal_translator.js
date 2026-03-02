const BRAILLE_ASCII_POSITION = 0x2800;

class NormalTranslator {
	lex(input) {
		return input.split("").map((word) => new Token(TokenType.WORD, word));
	}

	translate(tokens) {
		return tokens.map(
			(t) => new Token(t.type, t.value.split("").map(charToBraille)),
		);
	}
}

function charToBraille(c) {
	if (c in CONFIG.letters) {
		return String.fromCharCode(BRAILLE_ASCII_POSITION + CONFIG.letters[c]);
	}
	return c;
}
