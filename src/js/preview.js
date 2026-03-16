class Preview {
	#node;

	constructor(node) {
		this.#node = node;
	}

	render(tokens) {
		const tokenNodes = tokens.map((t) => t.node);
		this.#node.replaceChildren(...tokenNodes);
	}
}
