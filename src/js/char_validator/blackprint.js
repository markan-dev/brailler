function blackprintCharValidator(char) {
	return /[a-ząćęłńóśźż\d\n +\-*/.,:;()]/i.test(char);
}
