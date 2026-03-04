class App {
	#inputMode;

	input;
	modeDisplay;
	output;
	switchModeBtn;
	translatorNode;

	constructor() {
		this.translator = document.getElementById("translator");
		this.modeDisplay = document.getElementById("mode-display");
		this.input = document.getElementById("input");
		this.output = document.getElementById("output");
		this.switchModeBtn = document.getElementById("switch-mode-btn");

		this.input.addEventListener("input", handleInputChange(this));
		this.switchModeBtn.addEventListener("click", switchMode(this));
		this.switchModeBtn.addEventListener("keydown", handleBtnClick);

		this.inputMode = getStorageItem("inputMode") ?? InputMode.NORMAL;
		this.inputValue = getStorageItem("inputValue") ?? "";
	}

	lex(input) {
		if (this.inputMode === InputMode.BRAILLE) {
			return brailleLexer(input);
		}
		return normalLexer(input);
	}

	translate(tokens) {
		if (this.inputMode === InputMode.BRAILLE) {
			return brailleTranslator(tokens);
		}
		return normalTranslator(tokens);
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
	const inputTokens = app.lex(app.inputValue);
	const outputTokens = app.translate(inputTokens);

	const [inputNodes, outputNodes] = createTokenNodes(inputTokens, outputTokens);

	const caretOffset = getCaretOffset(app.input);
	app.input.replaceChildren(...inputNodes);
	setCaretOffset(app.input, caretOffset);
	app.output.replaceChildren(...outputNodes);
};
