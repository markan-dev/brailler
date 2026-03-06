function blackprintCharValidator(char) {
	return /[\w\d\n +\-*/.,:;()]/.test(char);
}
