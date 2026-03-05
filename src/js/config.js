function brailleChar(pattern, emptyChar = ".") {
	const grid = pattern.replace(/\s/g, "");
	return (
		(grid[0] !== emptyChar) |
		((grid[1] !== emptyChar) << 3) |
		((grid[2] !== emptyChar) << 1) |
		((grid[3] !== emptyChar) << 4) |
		((grid[4] !== emptyChar) << 2) |
		((grid[5] !== emptyChar) << 5)
	);
}

const CONFIG = {
	brailleInputModeKeys: ["f", "d", "s", "j", "k", "l"],
	letters: {
		" ": brailleChar(`
			. .
			. .
			. .
		`),
		a: brailleChar(`
			0 .
			. .
			. .
		`),
		b: brailleChar(`
			0 .
			0 .
			. .
		`),
		c: brailleChar(`
			0 0
			. .
			. .
		`),
		d: brailleChar(`
			0 0
			. 0
			. .
		`),
		e: brailleChar(`
			0 .
			. 0
			. .
		`),
		f: brailleChar(`
			0 0
			0 .
			. .
		`),
		g: brailleChar(`
			0 0
			0 0
			. .
		`),
		h: brailleChar(`
			0 .
			0 0
			. .
		`),
		i: brailleChar(`
			. 0
			0 .
			. .
		`),
		j: brailleChar(`
			. 0
			0 0
			. .
		`),
		k: brailleChar(`
			0 .
			. .
			0 .
		`),
		l: brailleChar(`
			0 .
			0 .
			0 .
		`),
		m: brailleChar(`
			0 0
			. .
			0 .
		`),
		n: brailleChar(`
			0 0
			. 0
			0 .
		`),
		o: brailleChar(`
			0 .
			. 0
			0 .
		`),
		p: brailleChar(`
			0 0
			0 .
			0 .
		`),
		q: brailleChar(`
			0 0
			0 0
			0 .
		`),
		r: brailleChar(`
			0 .
			0 0
			0 .
		`),
		s: brailleChar(`
			. 0
			0 .
			0 .
		`),
		t: brailleChar(`
			. 0
			0 0
			0 .
		`),
		u: brailleChar(`
			0 .
			. .
			0 0
		`),
		v: brailleChar(`
			0 .
			0 .
			0 0
		`),
		w: brailleChar(`
			. 0
			0 0
			. 0
		`),
		x: brailleChar(`
			0 0
			. .
			0 0
		`),
		y: brailleChar(`
			0 0
			. 0
			0 0
		`),
		z: brailleChar(`
			0 .
			. 0
			0 0
		`),
		ą: brailleChar(`
			0 .
			. .
			. 0
		`),
		ć: brailleChar(`
			0 0
			. .
			. 0
		`),
		ę: brailleChar(`
			0 .
			. 0
			. 0
		`),
		ł: brailleChar(`
			0 .
			0 .
			. 0
		`),
		ń: brailleChar(`
			0 0
			. 0
			. 0
		`),
		ó: brailleChar(`
			. 0
			. .
			0 0
		`),
		ś: brailleChar(`
			. 0
			0 .
			. 0
		`),
		ź: brailleChar(`
			. 0
			0 .
			0 0
		`),
		ż: brailleChar(`
			0 0
			0 .
			0 0
		`),
	},
};
