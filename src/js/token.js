class Token {
	#node;
	#type;
	#value;

	constructor(type, value) {
		this.#node = document.createElement("span");
		this.#node.classList.add("token", type);
		this.#node.textContent = value;

		this.#value = value;
		this.#type = type;
	}

	get type() {
		return this.#type;
	}

	get value() {
		return this.#value;
	}

	get node() {
		return this.#node;
	}

	setHover(other) {
		const nodes = [this.node, other.node];

		const highlight = (enabled) => (_) => {
			for (const node of nodes) {
				node.classList.toggle("hovered", enabled);
			}
		};

		for (const node of nodes) {
			node.addEventListener("mouseover", highlight(true));
			node.addEventListener("mouseout", highlight(false));
		}

		this.node.addEventListener("mouseover", (_) => other.node.scrollIntoView());
		other.node.addEventListener("mouseover", (_) => this.node.scrollIntoView());
	}
}
