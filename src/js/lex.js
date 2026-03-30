import { Token } from "./token.js";
import { TokenType } from "./token_type.js";

export function lexLiterary(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}

export function lexMathematical(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}

export function lexChemical(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}
