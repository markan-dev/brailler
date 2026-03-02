class BrailleTranslator {
	lex(input) {
		return input.split("").map((word) => new Token(TokenType.WORD, word));
	}

	translate(tokens) {
		return tokens;
	}
}
