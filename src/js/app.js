const TRANSLATORS = Object.freeze({
	[InputMode.NORMAL]: normalTranslator,
	[InputMode.BRAILLE]: brailleTranslator,
});

const LEXERS = Object.freeze({
	[InputMode.NORMAL]: normalLexer,
	[InputMode.BRAILLE]: brailleLexer,
});

const CHAR_VALIDATORS = {
	[InputMode.NORMAL]: normalCharValidator,
	[InputMode.BRAILLE]: brailleCharValidator,
};

class App {
	#inputMode;
	#brailleKeys;

	constructor() {
		this.translator = document.getElementById("translator");
		this.input = document.getElementById("input");
		this.switchModeBtn = document.getElementById("switch-mode-btn");
		this.output = document.getElementById("output");
		this.charCountDisplay = document.getElementById("char-count-display");
		this.modeDisplay = document.getElementById("mode-display");

		this.input.addEventListener("input", this.#handleInputChange.bind(this));
		this.input.addEventListener("keydown", this.#handleInputKeydown.bind(this));
		this.input.addEventListener("keyup", this.#handleInputKeyup.bind(this));
		this.switchModeBtn.addEventListener("click", this.#switchMode.bind(this));
		this.switchModeBtn.addEventListener("keydown", handleBtnClick);

		this.#brailleKeys = this.#createBrailleKeys();
		this.inputMode = getStorageItem("inputMode") ?? InputMode.NORMAL;
		this.inputValue = getStorageItem("inputValue") ?? "";
		setCaretPosition(this.input, this.inputValue.length);
	}

	set inputValue(value) {
		const prevCaretPos = getCaretPosition(this.input);
		const filtered = value
			.split("")
			.filter(CHAR_VALIDATORS[this.inputMode])
			.join("");

		setStorageItem("inputValue", filtered);
		this.input.textContent = filtered;
		this.charCountDisplay.textContent = filtered.length;

		const inputTokens = LEXERS[this.inputMode](filtered);
		const outputTokens = TRANSLATORS[this.inputMode](inputTokens);
		const [inputNodes, outputNodes] = createTokenNodes(
			inputTokens,
			outputTokens,
		);

		this.input.replaceChildren(...inputNodes);
		this.output.replaceChildren(...outputNodes);

		const offset = filtered.length - value.length;
		const caretPos = clamp(prevCaretPos + offset, 0, filtered.length);
		setCaretPosition(this.input, caretPos);
	}

	get inputValue() {
		return this.input.textContent;
	}

	set inputMode(value) {
		setStorageItem("inputMode", value);
		this.#inputMode = value;
		this.modeDisplay.textContent = value;
		this.translator.setAttribute("data-input-mode", value);

		for (const key of this.#brailleKeys) {
			key.pressed = false;
			key.wasPressed = false;
		}
	}

	get inputMode() {
		return this.#inputMode;
	}

	#handleInputChange(_) {
		this.inputValue = this.inputValue;
	}

	#handleInputKeydown(e) {
		if (this.inputMode !== InputMode.BRAILLE) {
			return;
		}

		if (e.key === " ") {
			this.#writeInput(brailleCharFromOffset(0));
			return;
		}

		for (const key of this.#brailleKeys) {
			if (key.name === e.key) {
				key.pressed = true;
				key.wasPressed = true;
			}
		}
	}

	#handleInputKeyup(e) {
		if (this.inputMode !== InputMode.BRAILLE) {
			return;
		}

		for (const key of this.#brailleKeys) {
			if (key.name === e.key) {
				key.pressed = false;
			}
		}

		if (
			this.#brailleKeys.every((key) => !key.pressed) &&
			this.#brailleKeys.some((key) => key.wasPressed)
		) {
			const charOffset = this.#brailleKeys
				.map((key) => key.wasPressed)
				.reduce((offset, wasPressed, i) => offset | (wasPressed << i));

			this.#writeInput(brailleCharFromOffset(charOffset));

			for (const key of this.#brailleKeys) {
				key.wasPressed = false;
			}
		}
	}

	#writeInput(value) {
		const prevValueLength = this.inputValue.length;
		const caretPos = getCaretPosition(this.input);
		this.inputValue =
			this.inputValue.slice(0, caretPos) +
			value +
			this.inputValue.slice(caretPos);

		const offset = this.inputValue.length - prevValueLength;
		setCaretPosition(this.input, caretPos + offset);
		caretPos;
	}

	#createBrailleKeys() {
		const display = document.getElementById("braille-input-display");
		const dots = Array.from(display.getElementsByClassName("dot"));
		return CONFIG.brailleInputModeKeys.map(
			(name, i) => new BrailleKey(name, dots[i]),
		);
	}

	#switchMode() {
		if (this.inputMode === InputMode.BRAILLE) {
			this.inputMode = InputMode.NORMAL;
		} else {
			this.inputMode = InputMode.BRAILLE;
		}

		this.inputValue = this.output.textContent;
		setCaretPosition(this.input, this.inputValue.length);
		this.input.focus();
	}
}

class BrailleKey {
	#dot;
	#wasPressed;

	constructor(name, dot) {
		this.name = name;
		this.pressed = false;
		this.#wasPressed = false;
		this.#dot = dot;
	}

	set wasPressed(value) {
		this.#wasPressed = value;
		toggleClass(this.#dot, "active", value);
	}

	get wasPressed() {
		return this.#wasPressed;
	}
}
