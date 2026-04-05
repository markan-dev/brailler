import { Token } from "./token.js";
import { zip } from "./utils/array.js";

function translate(char) {
	return (tokens) => {
		const outputTokens = tokens.map((t) => new Token(t.type, char, true));

		for (const [input, output] of zip(tokens, outputTokens)) {
			input.setHover(output);
		}

		return outputTokens;
	};
}

export const translateLiterary = translate("l");
export const translateMathematical = translate("m");
export const translateChemical = translate("c");
