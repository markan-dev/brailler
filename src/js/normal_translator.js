const BRAILLE_ASCII_POSITION = 0x2800;

class NormalTranslator {
	lex(input) {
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

	translate(tokens) {
		return tokens.map(
			(t) => new Token(t.type, t.value.split("").map(charToBraille).join("")),
		);
	}
}

function charToBraille(c) {
	if (c in CONFIG.letters) {
		return String.fromCharCode(BRAILLE_ASCII_POSITION + CONFIG.letters[c]);
	}
	return c;
}
