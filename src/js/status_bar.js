class StatusBar {
	#notation;
	#charCount;

	constructor(node) {
		this.#notation = node.querySelector(".notation");
		this.#charCount = node.querySelector(".char-count");
	}

	set notation(value) {
		this.#notation.textContent = value;
	}

	get notation() {
		return this.#notation.textContent;
	}

	set charCount(value) {
		this.#charCount.textContent = value;
	}

	get charCount() {
		return this.#charCount.textContent;
	}
}
