const BRAILLE_LEXERS = Object.freeze({
	[BrailleNotation.LITERARY]: lex,
	[BrailleNotation.CHEMICAL]: lex,
	[BrailleNotation.MATHEMATICAL]: lex,
});

function lex(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}
