class Preview {
	#node;

	constructor(node) {
		this.#node = node;
	}

	render(tokens) {
		const tokenNodes = tokens.map((t) => t.asNode());
		this.#node.replaceChildren(...tokenNodes);
	}
}
