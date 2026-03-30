const BRAILLE_ASCII_POSITION = 0x2800;
const BRAILLE_ASCII_END = BRAILLE_ASCII_POSITION + 0xff;

export function brailleCharFromOffset(offset) {
	return String.fromCharCode(BRAILLE_ASCII_POSITION + offset);
}

export function brailleCharFromDots(dots) {
	const offset = dots.reduce((offset, dot, i) => offset | (dot << i));
	return brailleCharFromOffset(offset);
}

export function brailleCharFromLetter(c) {
	return BRAILLE_CHARS[c];
}

export function isBrailleChar(char) {
	const code = char.codePointAt(0);
	return code >= BRAILLE_ASCII_POSITION && code <= BRAILLE_ASCII_END;
}

function createBrailleChars(patterns) {
	return Object.fromEntries(
		Object.entries(patterns).map(([c, p]) => [c, brailleCharFromPattern(p)]),
	);
}

function brailleCharFromPattern(pattern, emptyChar = ".") {
	const grid = pattern.split("").filter((c) => /\S/g.test(c));
	const dots = [0, 2, 4, 1, 3, 5].map((i) => grid[i] !== emptyChar);
	return brailleCharFromDots(dots);
}

const BRAILLE_CHARS = createBrailleChars({
	" ": `
		. .
		. .
		. .
	`,
	a: `
		0 .
		. .
		. .
	`,
	b: `
		0 .
		0 .
		. .
	`,
	c: `
		0 0
		. .
		. .
	`,
	d: `
		0 0
		. 0
		. .
	`,
	e: `
		0 .
		. 0
		. .
	`,
	f: `
		0 0
		0 .
		. .
	`,
	g: `
		0 0
		0 0
		. .
	`,
	h: `
		0 .
		0 0
		. .
	`,
	i: `
		. 0
		0 .
		. .
	`,
	j: `
		. 0
		0 0
		. .
	`,
	k: `
		0 .
		. .
		0 .
	`,
	l: `
		0 .
		0 .
		0 .
	`,
	m: `
		0 0
		. .
		0 .
	`,
	n: `
		0 0
		. 0
		0 .
	`,
	o: `
		0 .
		. 0
		0 .
	`,
	p: `
		0 0
		0 .
		0 .
	`,
	q: `
		0 0
		0 0
		0 .
	`,
	r: `
		0 .
		0 0
		0 .
	`,
	s: `
		. 0
		0 .
		0 .
	`,
	t: `
		. 0
		0 0
		0 .
	`,
	u: `
		0 .
		. .
		0 0
	`,
	v: `
		0 .
		0 .
		0 0
	`,
	w: `
		. 0
		0 0
		. 0
	`,
	x: `
		0 0
		. .
		0 0
	`,
	y: `
		0 0
		. 0
		0 0
	`,
	z: `
		0 .
		. 0
		0 0
	`,
	ą: `
		0 .
		. .
		. 0
	`,
	ć: `
		0 0
		. .
		. 0
	`,
	ę: `
		0 .
		. 0
		. 0
	`,
	ł: `
		0 .
		0 .
		. 0
	`,
	ń: `
		0 0
		. 0
		. 0
	`,
	ó: `
		. 0
		. .
		0 0
	`,
	ś: `
		. 0
		0 .
		. 0
	`,
	ź: `
		. 0
		0 .
		0 0
	`,
	ż: `
		0 0
		0 .
		0 0
	`,
});
