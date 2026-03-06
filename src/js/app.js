const TRANSLATORS = Object.freeze({
	[InputMode.BLACKPRINT]: blackprintTranslator,
	[InputMode.BRAILLE]: brailleTranslator,
});

const LEXERS = Object.freeze({
	[InputMode.BLACKPRINT]: blackprintLexer,
	[InputMode.BRAILLE]: brailleLexer,
});

const CHAR_VALIDATORS = Object.freeze({
	[InputMode.BLACKPRINT]: blackprintCharValidator,
	[InputMode.BRAILLE]: brailleCharValidator,
});

class App {
	#inputMode;
	#brailleKeys;

	constructor(inputMode, brailleKeys) {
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

		this.#brailleKeys = this.#createBrailleKeys(brailleKeys);
		this.inputMode = getStorageItem("inputMode") ?? inputMode;
		this.inputValue = getStorageItem("inputValue") ?? "";
		this.caretPosition = this.inputValue.length;
	}

	set inputValue(value) {
		const prevCaretPos = this.caretPosition;
		const filtered = filterString(value, CHAR_VALIDATORS[this.inputMode]);
		this.charCountDisplay.textContent = filtered.length;
		setStorageItem("inputValue", filtered);

		const inputTokens = LEXERS[this.inputMode](filtered);
		const outputTokens = TRANSLATORS[this.inputMode](inputTokens);
		const [inputNodes, outputNodes] = createTokenNodes(
			inputTokens,
			outputTokens,
		);

		this.input.replaceChildren(...inputNodes);
		this.output.replaceChildren(...outputNodes);

		const offset = filtered.length - value.length;
		this.caretPosition = clamp(prevCaretPos + offset, 0, filtered.length);
	}

	get inputValue() {
		return this.input.textContent;
	}

	set inputMode(value) {
		setStorageItem("inputMode", value);
		this.#inputMode = value;
		this.modeDisplay.textContent = value;
		this.translator.setAttribute("data-input-mode", value);
		toggleClass(this.input, "braille", value === InputMode.BRAILLE);
		toggleClass(this.output, "braille", value !== InputMode.BRAILLE);

		for (const key of this.#brailleKeys) {
			key.reset();
		}
	}

	get inputMode() {
		return this.#inputMode;
	}

	set caretPosition(value) {
		setCaretPosition(this.input, value);
	}

	get caretPosition() {
		return getCaretPosition(this.input);
	}

	#handleInputChange(e) {
		this.inputValue = e.target.textContent;
	}

	#handleInputKeydown(e) {
		if (this.inputMode !== InputMode.BRAILLE) {
			return;
		}

		if (e.key === " ") {
			this.#inputWrite(brailleCharFromLetter(" "));
			return;
		}

		for (const key of this.#brailleKeys) {
			key.keydown(e.key);
		}
	}

	#handleInputKeyup(e) {
		if (this.inputMode !== InputMode.BRAILLE) {
			return;
		}

		for (const key of this.#brailleKeys) {
			key.keyup(e.key);
		}

		if (
			this.#brailleKeys.every((key) => !key.pressed) &&
			this.#brailleKeys.some((key) => key.wasPressed)
		) {
			const dots = this.#brailleKeys.map((key) => key.wasPressed);
			this.#inputWrite(brailleCharFromDots(dots));

			for (const key of this.#brailleKeys) {
				key.wasPressed = false;
			}
		}
	}

	#inputWrite(value) {
		const prevValueLength = this.inputValue.length;
		const prevCaretPos = this.caretPosition;
		this.inputValue = withSubstr(this.inputValue, value, prevCaretPos);
		const offset = this.inputValue.length - prevValueLength;
		this.caretPosition = prevCaretPos + offset;
	}

	#createBrailleKeys(keys) {
		const display = document.getElementById("braille-input-display");
		const dots = Array.from(display.getElementsByClassName("dot"));
		return zip(keys, dots).map(([key, dot]) => new BrailleKey(key, dot));
	}

	#switchMode() {
		if (this.inputMode === InputMode.BRAILLE) {
			this.inputMode = InputMode.BLACKPRINT;
		} else {
			this.inputMode = InputMode.BRAILLE;
		}

		this.inputValue = this.output.textContent;
		this.caretPosition = this.inputValue.length;
		this.input.focus();
	}
}
