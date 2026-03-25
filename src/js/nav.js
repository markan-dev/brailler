class Nav {
	notationBtnPressed;
	downloadBtnPressed;

	constructor(node) {
		this.notationBtnPressed = new Signal();
		this.downloadBtnPressed = new Signal();

		const notationButton = node.querySelector(".notation-button");
		const downloadButton = node.querySelector(".download-button");

		notationButton.addEventListener("click", () =>
			this.notationBtnPressed.emit(),
		);

		downloadButton.addEventListener("click", () =>
			this.downloadBtnPressed.emit(),
		);
	}
}
