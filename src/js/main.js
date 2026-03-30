function main() {
	const storage = new Storage();
	const notationConfig = BRAILLE_NOTATION[storage.notation];

	const app = new App(getById("app"), storage.notation);

	const textarea = new BrailleTextArea(
		getById("braille-textarea"),
		storage.textAreaValue,
		notationConfig.lexer,
		CONFIG.maxValueLength,
	);

	const nav = new Nav(
		getById("nav"),
		getById("favicon"),
		notationConfig.icon,
		notationConfig.faviconHref,
	);

	const keyboard = new BrailleKeyboard(
		getById("braille-keyboard"),
		CONFIG.keyNames,
		CONFIG.keyMap,
		CONFIG.invalidKeyNames,
	);

	const preview = new Preview(
		getById("preview"),
		textarea.tokens,
		notationConfig.translator,
	);

	const statusBar = new StatusBar(
		getById("status-bar"),
		notationConfig.name,
		textarea.value.length,
		CONFIG.maxValueLength,
	);

	textarea.blur.connect(keyboard.cancelError.bind(keyboard));
	textarea.keyUp.connect(keyboard.handleKeyUp.bind(keyboard));
	textarea.keyDown.connect(keyboard.handleKeyDown.bind(keyboard));
	textarea.valueChanged.connect((value) => {
		statusBar.charCount = value.length;
		storage.textAreaValue = value;
		preview.render(textarea.tokens);
	});

	nav.notationBtnPressed.connect(() => {
		const notation = cycleEnum(app.notation, BrailleNotation);
		const { name, translator, lexer, faviconHref, icon } =
			BRAILLE_NOTATION[notation];
		app.notation = notation;
		storage.notation = notation;
		statusBar.notationName = name;
		preview.translator = translator;
		textarea.lexer = lexer;
		nav.faviconHref = faviconHref;
		nav.notationButtonValue = icon;
		textarea.reflow();
		textarea.focus();
	});
	nav.downloadBtnPressed.connect(() =>
		downloadFile("brailler.txt", "text/plain", textarea.value),
	);

	keyboard.keyPressed.connect(textarea.insert.bind(textarea));
	keyboard.inputError.connect((message) => {
		textarea.isError = true;
		statusBar.errorMessage = message;
	});
	keyboard.inputErrorCanceled.connect(() => {
		textarea.isError = false;
		statusBar.errorMessage = "";
	});
}

main();
