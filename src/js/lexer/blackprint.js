const SEQUENCE_REGEXES = Object.freeze({
	[TokenType.WORD]: /[a-ząćęłńóśźż]/i,
	[TokenType.NUMBER]: /\d/,
	[TokenType.WHITESPACE]: /\s/,
});

const CHAR_REGEXES = Object.freeze({
	[TokenType.OPERATOR]: /[+\-*/]/,
	[TokenType.PUNCTATION]: /[.,:;]/,
	[TokenType.PARENTHESIS]: /[()]/,
});

const READERS = Object.freeze([readSequence, readChar]);

function blackprintLexer(input) {
	const tokens = [];
	let i = 0;
	while (i < input.length) {
		const token = read(input, i);
		if (token) {
			tokens.push(token);
			i += token.value.length;
		} else {
			tokens.push(new Token(TokenType.UNKNOWN, input[i++]));
		}
	}
	return tokens;
}

function read(input, i) {
	for (const reader of READERS) {
		const token = reader(input, i);
		if (token) {
			return token;
		}
	}
	return null;
}

function readSequence(input, i) {
	for (const [tokenType, regex] of Object.entries(SEQUENCE_REGEXES)) {
		if (regex.test(input[i])) {
			const value = readMatching(input, i, regex);
			return new Token(tokenType, value);
		}
	}
	return null;
}

function readChar(input, i) {
	const c = input[i];
	for (const [tokenType, regex] of Object.entries(CHAR_REGEXES)) {
		if (regex.test(c)) {
			return new Token(tokenType, c);
		}
	}
	return null;
}
