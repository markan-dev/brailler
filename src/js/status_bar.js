class StatusBar {
	#notationName;
	#charCount;

	constructor(node, notationName, charCount, maxCharCount) {
		this.#notationName = node.querySelector(".notation");
		this.#charCount = node.querySelector(".char-count");

		this.notationName = notationName;
		this.charCount = charCount;

		const maxCharCountNode = node.querySelector(".max-char-count");
		maxCharCountNode.textContent = maxCharCount;
	}

	set notationName(value) {
		this.#notationName.textContent = value;
	}

	get notationName() {
		return this.#notationName.textContent;
	}

	set charCount(value) {
		this.#charCount.textContent = value;
	}

	get charCount() {
		return this.#charCount.textContent;
	}
}
