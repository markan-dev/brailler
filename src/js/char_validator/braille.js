const BRAILLE_ASCII_POSITION = 0x2800;
const BRAILLE_ASCII_END = BRAILLE_ASCII_POSITION + 0xff;

function isBrailleChar(char) {
	const code = char.codePointAt(0);
	return code >= BRAILLE_ASCII_POSITION && code <= BRAILLE_ASCII_END;
}

function brailleCharValidator(char) {
	return isBrailleChar(char) || char === "\n";
}
