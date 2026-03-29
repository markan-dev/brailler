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

		this.#notationButton.addEventListener(
			"click",
			this.notationBtnPressed.emit.bind(this.notationBtnPressed),
		);

		const downloadButton = node.querySelector(".download-button");
		downloadButton.addEventListener(
			"click",
			this.downloadBtnPressed.emit.bind(this.downloadBtnPressed),
		);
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
