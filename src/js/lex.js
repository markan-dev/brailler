function lexLiterary(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}

function lexMathematical(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}

function lexChemical(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}
