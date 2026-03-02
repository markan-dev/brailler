class Token {
	type;
	value;

	constructor(type, value) {
		this.type = type;
		this.value = value;
	}
}

const TokenType = Object.freeze({
	WORD: "WORD",
	NUMBER: "NUMBER",
});

const InputMode = Object.freeze({
	NORMAL: "NORMAL",
	BRAILLE: "BRAILLE",
});

class NormalTranslator {
	lex(input) {
		return input.split("").map((word) => new Token(TokenType.WORD, word));
	}

	translate(tokens) {
		return tokens;
	}
}

class BrailleTranslator {
	lex(input) {
		return input.split("").map((word) => new Token(TokenType.WORD, word));
	}

	translate(tokens) {
		return tokens;
	}
}

const TRANSLATORS = Object.freeze({
	[InputMode.NORMAL]: new NormalTranslator(),
	[InputMode.BRAILLE]: new BrailleTranslator(),
});

const TOKEN_CLASSES = {
	[TokenType.NUMBER]: "number",
	[TokenType.WORD]: "word",
};

const BRAILLE_ASCII_POSITION = 0x2800;
const HOVERED_TOKEN_CLASS = "hovered";
const INPUT_MODE_COLOR_PROP_NAME = "--mode-color";

const CONFIG = {
	modeColors: {
		[InputMode.NORMAL]: "#61AEEE",
		[InputMode.BRAILLE]: "#97C278",
	},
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

function brailleChar(pattern, emptyChar = ".") {
	const grid = pattern.replace(/\s/g, "");
	return (
		((grid[0] !== emptyChar) << 5) |
		((grid[1] !== emptyChar) << 2) |
		((grid[2] !== emptyChar) << 4) |
		((grid[3] !== emptyChar) << 1) |
		((grid[4] !== emptyChar) << 3) |
		(grid[5] !== emptyChar)
	);
}

document.addEventListener("DOMContentLoaded", main);

function main() {
	new App(InputMode.NORMAL);
}

class App {
	#inputMode;
	input;
	output;
	switchModeBtn;
	mode;

	constructor(inputMode) {
		this.input = document.getElementById("input");
		this.output = document.getElementById("output");
		this.mode = document.getElementById("mode-display");
		this.switchModeBtn = document.getElementById("switch-mode-btn");

		this.inputMode = inputMode;

		this.input.addEventListener("input", handleInputChange(this));

		this.switchModeBtn.addEventListener("click", switchMode(this));
		this.switchModeBtn.addEventListener("keydown", handleBtnClick);
	}

	set inputMode(mode) {
		this.#inputMode = mode;
		this.mode.textContent = mode;

		const modeColor = CONFIG.modeColors[mode];
		document.body.style.setProperty(INPUT_MODE_COLOR_PROP_NAME, modeColor);
	}

	get inputMode() {
		return this.#inputMode;
	}
}

const switchMode = (app) => () => {
	if (app.inputMode === InputMode.BRAILLE) {
		app.inputMode = InputMode.NORMAL;
	} else {
		app.inputMode = InputMode.BRAILLE;
	}

	[app.output.innerHTML, app.input.innerHTML] = [
		app.input.innerHTML,
		app.output.innerHTML,
	];

	app.input.focus();
};

function handleBtnClick(e) {
	if (["Enter", " "].includes(e.key)) {
		e.target.click();
		e.preventDefault();
	}
}

const handleInputChange = (app) => (e) => {
	const inputText = e.target.textContent;
	const translator = TRANSLATORS[app.inputMode];
	const inputTokens = translator.lex(inputText);
	const outputTokens = translator.translate(inputTokens);

	const [inputNodes, outputNodes] = createTokenNodes(inputTokens, outputTokens);
	const carretOffset = getCarretOffset(app.input);
	setChildrenNodes(app.input, inputNodes);
	setCarretOffset(app.input, carretOffset);
	setChildrenNodes(app.output, outputNodes);
};

function setChildrenNodes(node, children) {
	node.innerHTML = "";
	children.forEach((c) => {
		node.appendChild(c);
	});
}

function createTokenNode(t) {
	const node = document.createElement("span");
	node.textContent = t.value;
	node.classList.add("token", TOKEN_CLASSES[t.type]);
	return node;
}

function createTokenNodes(inputTokens, outputTokens) {
	const inputNodes = inputTokens.map(createTokenNode);
	const outputNodes = outputTokens.map(createTokenNode);
	for (const [i, node] of Object.entries(inputNodes)) {
		const outputNode = outputNodes[i];
		const highlight = (state) => (_) => {
			toggleClass(node, state, HOVERED_TOKEN_CLASS);
			toggleClass(outputNode, state, HOVERED_TOKEN_CLASS);
		};

		node.addEventListener("mouseover", highlight(true));
		outputNode.addEventListener("mouseover", highlight(true));
		node.addEventListener("mouseout", highlight(false));
		outputNode.addEventListener("mouseout", highlight(false));
	}
	return [inputNodes, outputNodes];
}

function toggleClass(node, includes, cls) {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
}

function selectionOffset(container, carretNode, offset) {
	if (carretNode.nodeType === Node.TEXT_NODE) {
		carretNode = carretNode.parentNode;
	}

	if (carretNode === container) {
		return offset;
	}

	let index = 0;

	for (const child of container.children) {
		if (child === carretNode) {
			return index + offset;
		}
		index += child.textContent.length;
	}

	return null;
}

function getCarretOffset(node) {
	const selection = window.getSelection();
	if (selection.rangeCount === 0) {
		return null;
	}

	const range = selection.getRangeAt(0);

	const start = selectionOffset(node, range.startContainer, range.startOffset);
	const end = selectionOffset(node, range.endContainer, range.endOffset);

	if ([start, end].some((i) => i === null)) {
		return null;
	}

	return Math.max(start, end);
}

function setCarretOffset(node, offset) {
	let carretOffset = offset;
	let carretNode = node;
	for (const child of node.children) {
		carretNode = child;
		const childLength = child.textContent.length;
		if (childLength >= carretOffset) {
			break;
		}
		carretOffset -= childLength;
	}

	setSelection(carretNode, carretOffset);
}

function setSelection(carretNode, carretOffset) {
	const selection = window.getSelection();
	const range = document.createRange();
	range.setStart(carretNode, carretOffset);
	range.collapse(true);
	selection.removeAllRanges();
	selection.addRange(range);
}
