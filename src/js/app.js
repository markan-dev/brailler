class App {
	#node;
	#notation;

	constructor(node, notation) {
		this.#node = node;
		this.notation = notation;
	}

	set notation(value) {
		this.#notation = value;
		this.#node.setAttribute("data-notation", value);
	}

	get notation() {
		return this.#notation;
	}
}
