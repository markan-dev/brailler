export class Preview {
	#node;
	#translator;

	constructor(node, inputTokens, translator) {
		this.#node = node;
		this.translator = translator;
		this.render(inputTokens);
	}

	set translator(value) {
		this.#translator = value;
	}

	get translator() {
		return this.#translator;
	}

	render(inputTokens) {
		const previewTokens = this.#translator(inputTokens);
		const tokenNodes = previewTokens.map((t) => t.node);
		this.#node.replaceChildren(...tokenNodes);
	}
}
