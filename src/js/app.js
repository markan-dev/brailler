const INPUT_MODE_ATTR_NAME = "data-input-mode";

const InputMode = Object.freeze({
	NORMAL: "NORMAL",
	BRAILLE: "BRAILLE",
});

const TRANSLATORS = Object.freeze({
	[InputMode.NORMAL]: new NormalTranslator(),
	[InputMode.BRAILLE]: new BrailleTranslator(),
});

class App {
	#inputMode;
	translator;
	input;
	output;
	switchModeBtn;
	mode;

	constructor(inputMode) {
		this.translator = document.getElementById("translator");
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
		this.translator.setAttribute(INPUT_MODE_ATTR_NAME, mode);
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

	app.input.textContent = app.output.textContent;
	app.input.dispatchEvent(new Event("input"));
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
	inputNodes.appendChild(document.createElement("br"));
	setChildrenNodes(app.input, inputNodes);
	setCarretOffset(app.input, carretOffset);
	setChildrenNodes(app.output, outputNodes);
};
