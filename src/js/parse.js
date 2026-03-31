import { Token } from "./token.js";
import { TokenType } from "./token_type.js";

export function parseLiterary(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}

export function parseMathematical(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}

export function parseChemical(input) {
	return input.split("").map((word) => new Token(TokenType.WORD, word));
}
