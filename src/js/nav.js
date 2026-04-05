import { Signal } from "./signal.js";
import { addEventListeners } from "./utils/node.js";

export class Nav {
	#notationButton;

	notationBtnPressed = new Signal();
	downloadBtnPressed = new Signal();

	constructor(node, icon) {
		this.#notationButton = node.querySelector(".notation-button");
		this.notationButtonIcon = icon;

		addEventListeners(this.#notationButton, {
			click: () => this.notationBtnPressed.emit(),
		});

		const downloadButton = node.querySelector(".download-button");
		addEventListeners(downloadButton, {
			click: () => this.downloadBtnPressed.emit(),
		});
	}

	set notationButtonIcon(value) {
		this.#notationButton.textContent = value;
	}

	get notationButtonIcon() {
		return this.#notationButton.textContent;
	}
}
