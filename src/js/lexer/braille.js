function brailleLexer(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}
