function normalCharValidator(char) {
	return /[\w\d\n +\-*/.,:;()]/.test(char);
}
