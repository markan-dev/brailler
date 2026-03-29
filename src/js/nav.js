const BUTTON_ICONS = Object.freeze({
	[BrailleNotation.LITERARY]: "󰉾",
	[BrailleNotation.CHEMICAL]: "",
	[BrailleNotation.MATHEMATICAL]: "󰏿",
});

const ICON_DIR = "./src/img/icon";
const FAVICON_FILENAMES = Object.freeze({
	[BrailleNotation.LITERARY]: "literary.png",
	[BrailleNotation.CHEMICAL]: "chemical.png",
	[BrailleNotation.MATHEMATICAL]: "mathematical.png",
});

class Nav {
	#notationButton;
	#favicon;

	notationBtnPressed = new Signal();
	downloadBtnPressed = new Signal();

	constructor(node, favicon, notation) {
		this.#notationButton = node.querySelector(".notation-button");
		this.#favicon = favicon;

		const downloadButton = node.querySelector(".download-button");

		this.setNotationIcon(notation);

		this.#notationButton.addEventListener("click", () =>
			this.notationBtnPressed.emit(),
		);

		downloadButton.addEventListener("click", () =>
			this.downloadBtnPressed.emit(),
		);
	}

	setNotationIcon(notation) {
		this.#notationButton.textContent = BUTTON_ICONS[notation];
		const fileName = FAVICON_FILENAMES[notation];
		this.#favicon.href = `${ICON_DIR}/${fileName}`;
	}
}
