function brailleCharValidator(char) {
	if (char === "\n") {
		return true;
	}
	const code = char.codePointAt(0);
	return code >= BRAILLE_ASCII_POSITION && code <= BRAILLE_ASCII_END;
}
