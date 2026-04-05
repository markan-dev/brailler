import { parseChemical, parseLiterary, parseMathematical } from "../parse.js";
import {
	translateChemical,
	translateLiterary,
	translateMathematical,
} from "../translate.js";

export const BrailleNotation = Object.freeze({
	LITERARY: "LITERARY",
	MATHEMATICAL: "MATHEMATICAL",
	CHEMICAL: "CHEMICAL",
});

export const BRAILLE_NOTATION = Object.freeze({
	[BrailleNotation.LITERARY]: {
		icon: "󰉾",
		faviconHref: "./src/img/icon/literary.png",
		name: "LITERACKA",
		parser: parseLiterary,
		translator: translateLiterary,
	},
	[BrailleNotation.MATHEMATICAL]: {
		icon: "󰏿",
		faviconHref: "./src/img/icon/mathematical.png",
		name: "MATEMATYCZNA",
		parser: parseMathematical,
		translator: translateMathematical,
	},
	[BrailleNotation.CHEMICAL]: {
		icon: "",
		faviconHref: "./src/img/icon/chemical.png",
		name: "CHEMICZNA",
		parser: parseChemical,
		translator: translateChemical,
	},
});
