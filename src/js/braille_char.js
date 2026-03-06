const BRAILLE_ASCII_POSITION = 0x2800;
const BRAILLE_ASCII_END = BRAILLE_ASCII_POSITION + 0xff;

function brailleCharFromOffset(offset) {
	return String.fromCharCode(BRAILLE_ASCII_POSITION + offset);
}

function brailleCharFromDots(dots) {
	const offset = dots.reduce((offset, dot, i) => offset | (dot << i));
	return brailleCharFromOffset(offset);
}

function brailleCharFromPattern(pattern, emptyChar = ".") {
	const grid = pattern.replace(/\s/g, "");
	const dots = [0, 2, 4, 1, 3, 5].map((i) => grid[i] !== emptyChar);
	return brailleCharFromDots(dots);
}

function brailleCharFromLetter(c) {
	return BRAILLE_CHARS[c];
}

const BRAILLE_CHARS = Object.freeze({
	" ": brailleCharFromPattern(`
		. .
		. .
		. .
	`),
	a: brailleCharFromPattern(`
		0 .
		. .
		. .
	`),
	b: brailleCharFromPattern(`
		0 .
		0 .
		. .
	`),
	c: brailleCharFromPattern(`
		0 0
		. .
		. .
	`),
	d: brailleCharFromPattern(`
		0 0
		. 0
		. .
	`),
	e: brailleCharFromPattern(`
		0 .
		. 0
		. .
	`),
	f: brailleCharFromPattern(`
		0 0
		0 .
		. .
	`),
	g: brailleCharFromPattern(`
		0 0
		0 0
		. .
	`),
	h: brailleCharFromPattern(`
		0 .
		0 0
		. .
	`),
	i: brailleCharFromPattern(`
		. 0
		0 .
		. .
	`),
	j: brailleCharFromPattern(`
		. 0
		0 0
		. .
	`),
	k: brailleCharFromPattern(`
		0 .
		. .
		0 .
	`),
	l: brailleCharFromPattern(`
		0 .
		0 .
		0 .
	`),
	m: brailleCharFromPattern(`
		0 0
		. .
		0 .
	`),
	n: brailleCharFromPattern(`
		0 0
		. 0
		0 .
	`),
	o: brailleCharFromPattern(`
		0 .
		. 0
		0 .
	`),
	p: brailleCharFromPattern(`
		0 0
		0 .
		0 .
	`),
	q: brailleCharFromPattern(`
		0 0
		0 0
		0 .
	`),
	r: brailleCharFromPattern(`
		0 .
		0 0
		0 .
	`),
	s: brailleCharFromPattern(`
		. 0
		0 .
		0 .
	`),
	t: brailleCharFromPattern(`
		. 0
		0 0
		0 .
	`),
	u: brailleCharFromPattern(`
		0 .
		. .
		0 0
	`),
	v: brailleCharFromPattern(`
		0 .
		0 .
		0 0
	`),
	w: brailleCharFromPattern(`
		. 0
		0 0
		. 0
	`),
	x: brailleCharFromPattern(`
		0 0
		. .
		0 0
	`),
	y: brailleCharFromPattern(`
		0 0
		. 0
		0 0
	`),
	z: brailleCharFromPattern(`
		0 .
		. 0
		0 0
	`),
	ą: brailleCharFromPattern(`
		0 .
		. .
		. 0
	`),
	ć: brailleCharFromPattern(`
		0 0
		. .
		. 0
	`),
	ę: brailleCharFromPattern(`
		0 .
		. 0
		. 0
	`),
	ł: brailleCharFromPattern(`
		0 .
		0 .
		. 0
	`),
	ń: brailleCharFromPattern(`
		0 0
		. 0
		. 0
	`),
	ó: brailleCharFromPattern(`
		. 0
		. .
		0 0
	`),
	ś: brailleCharFromPattern(`
		. 0
		0 .
		. 0
	`),
	ź: brailleCharFromPattern(`
		. 0
		0 .
		0 0
	`),
	ż: brailleCharFromPattern(`
		0 0
		0 .
		0 0
	`),
});
