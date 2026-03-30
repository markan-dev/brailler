class Selection {
	#position;
	#length;

	constructor(node, range) {
		const startRange = document.createRange();
		startRange.selectNodeContents(node);
		startRange.setEnd(range.startContainer, range.startOffset);
		this.#position = startRange.toString().length;
		this.#length = range.toString().length;
	}

	get start() {
		return this.#position;
	}

	get length() {
		return this.#length;
	}

	get end() {
		return this.#position + this.#length;
	}
}
