import { App } from "./app.js";
import { BrailleKeyboard } from "./braille_keyboard.js";
import { BRAILLE_NOTATION, BrailleNotation } from "./braille_notation.js";
import { BrailleTextArea } from "./braille_textarea.js";
import { CONFIG } from "./config.js";
import { cycleEnum } from "./enum.js";
import { downloadFile } from "./file.js";
import { Nav } from "./nav.js";
import { getById } from "./node_utils.js";
import { Preview } from "./preview.js";
import { StatusBar } from "./status_bar.js";
import { Storage } from "./storage.js";

function main() {
	const storage = new Storage();
	const notationConfig = BRAILLE_NOTATION[storage.notation];

	const app = new App(
		getById("app"),
		getById("favicon"),
		storage.notation,
		notationConfig.faviconHref,
	);

	const textarea = new BrailleTextArea(
		getById("braille-textarea"),
		storage.textAreaValue,
		notationConfig.parser,
		CONFIG.maxValueLength,
	);

	const nav = new Nav(getById("nav"), notationConfig.icon);

	const keyboard = new BrailleKeyboard(
		getById("braille-keyboard"),
		CONFIG.keyboardConfig,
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
		const { name, translator, parser, faviconHref, icon } =
			BRAILLE_NOTATION[notation];
		app.notation = notation;
		app.faviconHref = faviconHref;
		storage.notation = notation;
		statusBar.notationName = name;
		preview.translator = translator;
		textarea.parser = parser;
		nav.notationButtonIcon = icon;
		textarea.reflow();
		textarea.focus();
	});
	nav.downloadBtnPressed.connect(() =>
		downloadFile("brailler.txt", "text/plain", textarea.value),
	);

	keyboard.charInserted.connect(textarea.insert.bind(textarea));
	keyboard.charDeleted.connect(textarea.delete.bind(textarea));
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
