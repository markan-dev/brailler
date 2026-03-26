const NOTATION_NAMES = Object.freeze({
	LITERARY: "LITERACKA",
	MATHEMATICAL: "MATEMATYCZNA",
	CHEMICAL: "CHEMICZNA",
});

class StatusBar {
	#notation;
	#charCount;

	constructor(node, maxCharCount, notation, charCount) {
		this.#notation = node.querySelector(".notation");
		this.#charCount = node.querySelector(".char-count");
		this.notation = notation;
		this.charCount = charCount;

		const maxCharCountNode = node.querySelector(".max-char-count");
		maxCharCountNode.textContent = maxCharCount;
	}

	set notation(value) {
		this.#notation.textContent = NOTATION_NAMES[value];
	}

	get notation() {
		return this.notation.textContent;
	}

	set charCount(value) {
		this.#charCount.textContent = value;
	}

	get charCount() {
		return this.#charCount.textContent;
	}
}
