class Nav {
	#notationButton;
	#favicon;

	notationBtnPressed = new Signal();
	downloadBtnPressed = new Signal();

	constructor(node, favicon, icon, faviconHref) {
		this.#notationButton = node.querySelector(".notation-button");
		this.#favicon = favicon;
		this.notationButtonIcon = icon;
		this.faviconHref = faviconHref;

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

	set faviconHref(value) {
		this.#favicon.href = value;
	}

	get faviconHref() {
		return this.#favicon.href;
	}
}
