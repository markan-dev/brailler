const BRAILLE_ASCII_POSITION = 0x2800;

function normalLexer(input) {
	const tokens = [];
	let i = 0;
	while (i < input.length) {
		const c = input[i];
		if (/[A-Za-z]/g.test(c)) {
			let word = c;
			++i;
			while (/[A-Za-z]/g.test(input[i]) && i < input.length) {
				word += input[i];
				++i;
			}
			tokens.push(new Token(TokenType.WORD, word));
			continue;
		}
		if (/\d/g.test(c)) {
			let number = c;
			++i;
			while (/\d/g.test(input[i]) && i < input.length) {
				number += input[i];
				++i;
			}
			tokens.push(new Token(TokenType.NUMBER, number));
			continue;
		}
		tokens.push(new Token(TokenType.UNKNOWN, c));
		++i;
	}
	return tokens;
}
