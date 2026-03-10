const NOTATION_NAMES = Object.freeze({
	LITERARY: "LITERACKA",
	MATHEMATICAL: "MATEMATYCZNA",
	CHEMICAL: "CHEMICZNA",
});

class StatusBar {
	#notation;
	#charCount;

	constructor(node, maxCharCount) {
		this.#notation = node.querySelector(".notation");
		this.#charCount = node.querySelector(".char-count");

		const maxCharCountNode = node.querySelector(".max-char-count");
		maxCharCountNode.textContent = maxCharCount;
	}

	setNotation(value) {
		this.#notation.textContent = NOTATION_NAMES[value];
	}

	setCharCount(value) {
		this.#charCount.textContent = value;
	}
}
