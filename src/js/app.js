const TRANSLATORS = Object.freeze({
	[InputMode.NORMAL]: normalTranslator,
	[InputMode.BRAILLE]: brailleTranslator,
});

const LEXERS = Object.freeze({
	[InputMode.NORMAL]: normalLexer,
	[InputMode.BRAILLE]: brailleLexer,
});

class App {
	#inputMode;

	constructor() {
		this.translator = document.getElementById("translator");
		this.input = document.getElementById("input");
		this.switchModeBtn = document.getElementById("switch-mode-btn");
		this.output = document.getElementById("output");
		this.charCountDisplay = document.getElementById("char-count-display");
		this.modeDisplay = document.getElementById("mode-display");

		this.input.addEventListener("input", handleInputChange(this));
		this.switchModeBtn.addEventListener("click", switchMode(this));
		this.switchModeBtn.addEventListener("keydown", handleBtnClick);

		this.inputMode = getStorageItem("inputMode") ?? InputMode.NORMAL;
		this.inputValue = getStorageItem("inputValue") ?? "";
	}

	lex(...args) {
		return LEXERS[this.inputMode](...args);
	}

	translate(...args) {
		return TRANSLATORS[this.inputMode](...args);
	}

	set inputValue(value) {
		this.input.textContent = value;
		setCaretOffset(this.input, value.length);
		this.input.dispatchEvent(new Event("input"));
	}

	get inputValue() {
		return this.input.textContent;
	}

	get outputValue() {
		return this.output.textContent;
	}

	set charCount(value) {
		this.charCountDisplay.textContent = value;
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
}

const switchMode = (app) => (_) => {
	if (app.inputMode === InputMode.BRAILLE) {
		app.inputMode = InputMode.NORMAL;
	} else {
		app.inputMode = InputMode.BRAILLE;
	}
	app.inputValue = app.outputValue;
	app.input.focus();
};

const handleInputChange = (app) => (_) => {
	setStorageItem("inputValue", app.inputValue);
	app.charCount = app.inputValue.length;
	const inputTokens = app.lex(app.inputValue);
	const outputTokens = app.translate(inputTokens);

	const [inputNodes, outputNodes] = createTokenNodes(inputTokens, outputTokens);

	const caretOffset = getCaretOffset(app.input);
	app.input.replaceChildren(...inputNodes);
	setCaretOffset(app.input, caretOffset);
	app.output.replaceChildren(...outputNodes);
};
