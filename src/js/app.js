export class App {
	#node;
	#favicon;
	#notation;

	constructor(node, favicon, notation, faviconHref) {
		this.#node = node;
		this.#favicon = favicon;
		this.notation = notation;
		this.faviconHref = faviconHref;
	}

	set faviconHref(value) {
		this.#favicon.href = value;
	}

	get faviconHref() {
		return this.#favicon.href;
	}

	set notation(value) {
		this.#notation = value;
		this.#node.setAttribute("data-notation", value);
	}

	get notation() {
		return this.#notation;
	}
}
