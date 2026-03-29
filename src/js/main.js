function main() {
	const appNode = getById("app");
	const notation = storage.notation;
	const app = new App(appNode, notation);

	const notationConfig = BRAILLE_NOTATION[notation];

	const brailleKeyboardNode = getById("braille-keyboard");
	const { keyNames, keyMap, invalidKeyNames } = CONFIG;
	const keyboard = new BrailleKeyboard(
		brailleKeyboardNode,
		keyNames,
		keyMap,
		invalidKeyNames,
	);

	const navNode = getById("nav");
	const faviconNode = getById("favicon");
	const { icon, faviconHref } = notationConfig;
	const nav = new Nav(navNode, faviconNode, icon, faviconHref);

	const textareaNode = getById("braille-textarea");
	const value = storage.textAreaValue;
	const { lexer } = notationConfig;
	const { maxValueLength } = CONFIG;
	const textarea = new BrailleTextArea(
		textareaNode,
		value,
		lexer,
		maxValueLength,
	);

	const previewNode = getById("preview");
	const { translator } = notationConfig;
	const preview = new Preview(previewNode, textarea.tokens, translator);

	const statusBarNode = getById("status-bar");
	const charCount = value.length;
	const { name } = notationConfig;
	const statusBar = new StatusBar(
		statusBarNode,
		name,
		charCount,
		maxValueLength,
	);

	nav.notationBtnPressed.connect(() => {
		app.notation = cycleEnum(app.notation, BrailleNotation);
		textarea.focus();
	});
	nav.downloadBtnPressed.connect(() =>
		downloadFile("brailler.txt", "text/plain", textarea.value),
	);

	app.notationChanged.connect((notation) => {
		const { name, translator, lexer, faviconHref, icon } =
			BRAILLE_NOTATION[notation];
		statusBar.notationName = name;
		preview.translator = translator;
		textarea.lexer = lexer;
		nav.faviconHref = faviconHref;
		nav.notationButtonValue = icon;
		textarea.reflow();
		setStorageItem("notation", notation);
	});

	keyboard.keyPressed.connect(textarea.insert.bind(textarea));
	keyboard.inputError.connect((message) => {
		textarea.isError = true;
		statusBar.errorMessage = message;
	});
	keyboard.inputErrorCanceled.connect(() => {
		textarea.isError = false;
		statusBar.errorMessage = "";
	});

	textarea.blur.connect(keyboard.cancelError.bind(keyboard));
	textarea.keyUp.connect(keyboard.handleKeyUp.bind(keyboard));
	textarea.keyDown.connect(keyboard.handleKeyDown.bind(keyboard));
	textarea.valueChanged.connect((value) => {
		preview.render(textarea.tokens);
		statusBar.charCount = value.length;
		setStorageItem("textAreaValue", value);
	});
}

main();
