class Translator {
	#node;
	#notation;

	notationChanged;

	constructor(node) {
		this.#node = node;
		this.notationChanged = new Signal();
	}

	set notation(value) {
		this.#notation = value;
		this.#node.setAttribute("data-notation", value);
		this.notationChanged.emit(value);
	}

	get notation() {
		return this.#notation;
	}

	cycleNotation() {
		console.log("cycle notation");
	}
}
