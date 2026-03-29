const CONFIG = Object.freeze({
	maxValueLength: 2000,
	keyNames: ["f", "d", "s", "j", "k", "l"],
	invalidKeyNames: [
		"q",
		"w",
		"e",
		"r",
		"t",
		"y",
		"u",
		"i",
		"o",
		"p",
		"[",
		"]",
		"\\",
		"a",
		"g",
		"h",
		";",
		"'",
		"z",
		"x",
		"c",
		"v",
		"b",
		"n",
		"m",
		",",
		".",
		"/",
	],
	keyMap: { " ": brailleCharFromLetter(" "), Enter: "\n" },
});

function getTextAreaValue() {
	return getStorageItem("textAreaValue") ?? "";
}

function getNotation() {
	const notation = getStorageItem("notation");
	if (isEnumValue(notation, BrailleNotation)) {
		return notation;
	}
	return BrailleNotation.LITERARY;
}

function main() {
	const appNode = getById("app");
	const notation = getNotation();
	const app = new App(appNode, notation);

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
	const { icon, faviconHref } = BRAILLE_NOTATION[notation];
	const nav = new Nav(navNode, faviconNode, icon, faviconHref);

	const textareaNode = getById("braille-textarea");
	const value = getTextAreaValue();
	const { lexer } = BRAILLE_NOTATION[notation];
	const { maxValueLength } = CONFIG;
	const textarea = new BrailleTextArea(
		textareaNode,
		maxValueLength,
		value,
		lexer,
	);

	const previewNode = getById("preview");
	const { translator } = BRAILLE_NOTATION[notation];
	const preview = new Preview(previewNode, textarea.tokens, translator);

	const statusBarNode = getById("status-bar");
	const charCount = value.length;
	const { name } = BRAILLE_NOTATION[notation];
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

	textarea.keyUp.connect(keyboard.keyup.bind(keyboard));
	textarea.keyDown.connect((key) => {
		textarea.isError = false;
		statusBar.errorMessage = "";
		keyboard.keydown(key);
	});
	textarea.valueChanged.connect((value) => {
		preview.render(textarea.tokens);
		statusBar.charCount = value.length;
		setStorageItem("textAreaValue", value);
	});
}

main();
