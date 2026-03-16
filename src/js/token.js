class Token {
	#node;
	#type;
	#value;

	constructor(type, value) {
		this.#node = document.createElement("span");
		this.#node.classList.add("token", type);
		this.value = value;
		this.#type = type;
	}

	get type() {
		return this.#type;
	}

	set value(value) {
		this.#value = value;
		this.#node.textContent = value;
	}

	get value() {
		return this.#value;
	}

	get node() {
		return this.#node;
	}

	clone() {
		return new Token(this.type, this.value);
	}

	setHover(other) {
		const nodes = [this.node, other.node];

		const highlight = (state) => (_) => {
			for (const node of nodes) {
				setClass(node, "hovered", state);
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
