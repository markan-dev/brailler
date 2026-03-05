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

	constructor() {
		this.translator = document.getElementById("translator");
		this.input = document.getElementById("input");
		this.switchModeBtn = document.getElementById("switch-mode-btn");
		this.output = document.getElementById("output");
		this.charCountDisplay = document.getElementById("char-count-display");
		this.modeDisplay = document.getElementById("mode-display");

		this.input.addEventListener("input", () => this.#handleInputChange());
		this.switchModeBtn.addEventListener("click", () => this.#switchMode());
		this.switchModeBtn.addEventListener("keydown", handleBtnClick);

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

		const offset = value.length - filtered.length;
		const caretPos = clamp(prevCaretPos - offset, 0, filtered.length);
		setCaretPosition(this.input, caretPos);
	}

	get inputValue() {
		return this.input.textContent;
	}

	set inputMode(inputMode) {
		setStorageItem("inputMode", inputMode);
		this.#inputMode = inputMode;
		this.modeDisplay.textContent = inputMode;
		this.translator.setAttribute("data-input-mode", inputMode);
	}

	get inputMode() {
		return this.#inputMode;
	}

	#handleInputChange() {
		this.inputValue = this.inputValue;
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
