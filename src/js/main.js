main();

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
	const inputNode = document.getElementById("braille-textarea");
	const brailleKeyboardNode = document.getElementById("braille-keyboard");
	const statusBarNode = document.getElementById("status-bar");
	const previewNode = document.getElementById("preview");
	const translatorNode = document.getElementById("translator");
	const navNode = document.getElementById("nav");
	const faviconNode = document.getElementById("favicon");

	const keyNames = ["f", "d", "s", "j", "k", "l"];
	const maxLength = 3000;
	const notation = getNotation();
	const textareaValue = getTextAreaValue();

	const textarea = new BrailleTextArea(
		inputNode,
		maxLength,
		textareaValue,
		BRAILLE_LEXERS[notation],
	);

	const statusBar = new StatusBar(
		statusBarNode,
		maxLength,
		notation,
		textareaValue.length,
	);

	const keyboard = new BrailleKeyboard(brailleKeyboardNode, keyNames);
	const translator = new Translator(translatorNode, notation);
	const nav = new Nav(navNode, faviconNode, notation);
	const preview = new Preview(previewNode, BRAILLE_TRANSLATORS[notation]);

	preview.render(textarea.tokens);

	nav.notationBtnPressed.connect(() => {
		translator.notation = cycleEnum(translator.notation, BrailleNotation);
		textarea.focus();
	});
	nav.downloadBtnPressed.connect(() =>
		downloadFile("brailler.txt", "text/plain", textarea.value),
	);

	translator.notationChanged.connect((notation) => {
		statusBar.notation = notation;
		preview.translator = BRAILLE_TRANSLATORS[notation];
		textarea.lexer = BRAILLE_LEXERS[notation];
		textarea.write("");
		nav.setNotationIcon(notation);
		setStorageItem("notation", notation);
	});

	keyboard.keyPressed.connect(textarea.write.bind(textarea));

	textarea.keyDown.connect(keyboard.keydown.bind(keyboard));
	textarea.keyUp.connect(keyboard.keyup.bind(keyboard));
	textarea.valueChanged.connect((value) => {
		preview.render(textarea.tokens);
		statusBar.charCount = value.length;
		setStorageItem("textAreaValue", value);
	});
}
