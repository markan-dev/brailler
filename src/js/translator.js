class Translator {
	#node;
	#notation;

	notationChanged = new Signal();

	constructor(node, notation) {
		this.#node = node;
		this.notation = notation;
	}

	set notation(value) {
		this.#notation = value;
		this.#node.setAttribute("data-notation", value);
		this.notationChanged.emit(value);
	}

	get notation() {
		return this.#notation;
	}
}
