const BLACKPRINT_TOKEN_REGEXES = Object.freeze({
	[TokenType.WORD]: /[a-ząćęłńóśźż]/i,
	[TokenType.NUMBER]: /\d/,
	[TokenType.WHITESPACE]: /\s/,

	[TokenType.OPERATOR]: /[+\-*/]/,
	[TokenType.PUNCTATION]: /[.,:;]/,
	[TokenType.PARENTHESIS]: /[()]/,
});

function blackprintLexer(input) {
	const tokens = [];
	let i = 0;
	while (i < input.length) {
		let value = "";
		for (const [tokenType, regex] of Object.entries(BLACKPRINT_TOKEN_REGEXES)) {
			if (regex.test(input[i])) {
				value = readMatching(input, i, regex);
				tokens.push(new Token(tokenType, value));
				i += value.length;
				break;
			}
		}
		if (value.length === 0) {
			tokens.push(new Token(TokenType.UNKNOWN, input[i++]));
		}
	}
	return tokens;
}
