class Nav {
	#notationButton;
	#favicon;

	notationBtnPressed = new Signal();
	downloadBtnPressed = new Signal();

	constructor(node, favicon, icon, iconHref) {
		this.#notationButton = node.querySelector(".notation-button");
		this.#favicon = favicon;
		this.notationButtonValue = icon;
		this.iconHref = iconHref;

		addEventListeners(this.#notationButton, {
			click: () => this.notationBtnPressed.emit(),
		});

		const downloadButton = node.querySelector(".download-button");
		addEventListeners(downloadButton, {
			click: () => this.downloadBtnPressed.emit(),
		});
	}

	set notationButtonValue(value) {
		this.#notationButton.textContent = value;
	}

	get notationButtonValue() {
		return this.#notationButton.textContent;
	}

	set faviconHref(value) {
		this.#favicon.href = value;
	}

	get faviconHref() {
		return this.#favicon.href;
	}
}
