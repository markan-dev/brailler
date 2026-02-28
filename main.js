class Token {
	type;
	value;
	id;

	constructor(id, type, value) {
		this.id = id;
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
		return input;
	}

	translate(tokens) {
		return `TRANSLATED ${tokens}`;
	}
}

class BrailleTranslator {
	lex(input) {
		return input;
	}

	translate(tokens) {
		return `TRANSLATED ${tokens}`;
	}
}

const TRANSLATORS = Object.freeze({
	[InputMode.NORMAL]: new NormalTranslator(),
	[InputMode.BRAILLE]: new BrailleTranslator(),
});

const BRAILLE_ASCII_POSITION = 0x2800;

const CONFIG = {
	modeColors: {
		[InputMode.NORMAL]: "#61AEEE",
		[InputMode.BRAILLE]: "#97C278",
	},
	letters: {
		" ": 0b000000,
		a: 0b100000,
		b: 0b110000,
		c: 0b100100,
		d: 0b100110,
		e: 0b100010,
		f: 0b110100,
		g: 0b110110,
		h: 0b110010,
		i: 0b010100,
		j: 0b010110,
		k: 0b101000,
		l: 0b111000,
		m: 0b101100,
		n: 0b101110,
		o: 0b101010,
		p: 0b111100,
		q: 0b111110,
		r: 0b111010,
		s: 0b011100,
		t: 0b011110,
		u: 0b101001,
		v: 0b111001,
		w: 0b010111,
		x: 0b101101,
		y: 0b101111,
		z: 0b101011,
		ą: 0b100001,
		ć: 0b100101,
		ę: 0b100011,
		ł: 0b110001,
		ń: 0b100111,
		ó: 0b001101,
		ś: 0b010101,
		ź: 0b011101,
		ż: 0b111101,
	},
};

document.addEventListener("DOMContentLoaded", () => {
	new App(InputMode.NORMAL);
});

class App {
	#_inputMode;
	#inputTextarea;
	#outputTextarea;
	#switchModeBtn;
	#modeDisplay;

	constructor(inputMode) {
		this.#inputTextarea = document.getElementById("input-textarea");
		this.#outputTextarea = document.getElementById("output-textarea");
		this.#modeDisplay = document.getElementById("mode-display");
		this.#switchModeBtn = document.getElementById("switch-mode-btn");

		this.inputMode = inputMode;

		this.#inputTextarea.addEventListener(
			"input",
			this.#handleInputChange.bind(this),
		);

		this.#switchModeBtn.addEventListener("click", this.#switchMode.bind(this));
		this.#inputTextarea.focus();
	}

	set inputMode(mode) {
		this.#_inputMode = mode;
		this.#modeDisplay.textContent = mode;

		const modeColor = CONFIG.modeColors[mode];
		document.body.style.setProperty("--mode-color", modeColor);
	}

	get inputMode() {
		return this.#_inputMode;
	}

	#handleInputChange({ target }) {
		const inputText = target.value;
		const translator = TRANSLATORS[this.inputMode];
		const inputTokens = translator.lex(inputText);
		const outputTokens = translator.translate(inputTokens);

		displayTokens(this.#inputTextarea, inputTokens);
		displayTokens(this.#outputTextarea, outputTokens);
	}

	#switchMode() {
		if (this.inputMode === InputMode.BRAILLE) {
			this.inputMode = InputMode.NORMAL;
		} else {
			this.inputMode = InputMode.BRAILLE;
		}
		this.#inputTextarea.focus();
		[this.#outputTextarea.value, this.#inputTextarea.value] = [
			this.#inputTextarea.value,
			this.#outputTextarea.value,
		];
	}
}

function displayTokens(node, tokens) {
	node.value = tokens;
}
