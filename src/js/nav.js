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
		this.#notationButton.textContent = BUTTON_ICONS[notation];
		const favicon = document.getElementById("favicon");
		const fileName = FAVICON_FILENAMES[notation];
		favicon.href = `${ICON_DIR}/${fileName}`;
	}
}
