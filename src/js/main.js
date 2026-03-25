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

	const keyNames = ["f", "d", "s", "j", "k", "l"];
	const maxLength = 3000;

	const keyboard = new BrailleKeyboard(brailleKeyboardNode, keyNames);
	const textarea = new BrailleTextArea(inputNode, maxLength, lex);
	const statusBar = new StatusBar(statusBarNode, maxLength);
	const preview = new Preview(previewNode);
	const translator = new Translator(translatorNode);
	const nav = new Nav(navNode);

	nav.notationBtnPressed.connect(() => {
		translator.notation = cycleEnum(translator.notation, BrailleNotation);
		textarea.focus();
	});
	nav.downloadBtnPressed.connect(() =>
		downloadFile("brailler.txt", "text/plain", textarea.value),
	);

	translator.notationChanged.connect((notation) => {
		statusBar.notation = notation;
		nav.setNotationIcon(notation);
		setStorageItem("notation", notation);
	});

	keyboard.keyPressed.connect(textarea.write.bind(textarea));

	textarea.keyDown.connect(keyboard.keydown.bind(keyboard));
	textarea.keyUp.connect(keyboard.keyup.bind(keyboard));
	textarea.valueChanged.connect((value) => {
		const translatedTokens = translate(textarea.tokens);
		preview.render(translatedTokens);
		statusBar.setCharCount(value.length);
		setStorageItem("textAreaValue", value);
	});

	textarea.value = getTextAreaValue();
	textarea.caretPosition = textarea.value.length;
	translator.notation = getNotation();
}
