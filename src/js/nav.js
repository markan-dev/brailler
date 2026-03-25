const BRAILLE_NOTATION_ICONS = Object.freeze({
	[BrailleNotation.LITERARY]: "󰉾",
	[BrailleNotation.CHEMICAL]: "",
	[BrailleNotation.MATHEMATICAL]: "󰏿",
});

class Nav {
	#notationButton;

	notationBtnPressed;
	downloadBtnPressed;

	constructor(node) {
		this.notationBtnPressed = new Signal();
		this.downloadBtnPressed = new Signal();

		this.#notationButton = node.querySelector(".notation-button");
		const downloadButton = node.querySelector(".download-button");

		this.#notationButton.addEventListener("click", () =>
			this.notationBtnPressed.emit(),
		);

		downloadButton.addEventListener("click", () =>
			this.downloadBtnPressed.emit(),
		);
	}

	setNotationIcon(notation) {
		this.#notationButton.textContent = BRAILLE_NOTATION_ICONS[notation];
	}
}
