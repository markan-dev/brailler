document.addEventListener("DOMContentLoaded", main);

function main() {
	const inputNode = document.getElementById("braille-textarea");
	const brailleKeyboardNode = document.getElementById("braille-keyboard");
	const statusBarNode = document.getElementById("status-bar");
	const previewNode = document.getElementById("preview");

	const keyNames = ["f", "d", "s", "j", "k", "l"];

	const keyboard = new BrailleKeyboard(brailleKeyboardNode, keyNames);
	const textarea = new BrailleTextArea(inputNode);
	const statusBar = new StatusBar(statusBarNode);
	const preview = new Preview(previewNode);

	keyboard.keyPressed.connect(textarea.write.bind(textarea));
	textarea.keyDown.connect(keyboard.keydown.bind(keyboard));
	textarea.keyUp.connect(keyboard.keyup.bind(keyboard));
	textarea.valueChanged.connect((value, tokens) => {
		statusBar.charCount = value.length;
		preview.render(translate(tokens));
		setStorageItem("inputValue", value);
	});

	textarea.value = getStorageItem("inputValue") ?? "";
	textarea.caretPosition = textarea.value.length;
}
