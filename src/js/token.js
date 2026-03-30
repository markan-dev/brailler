function createTokenNode(type, value, clickable) {
	const node = document.createElement("span");
	node.classList.add("token", type);
	node.textContent = value;
	if (clickable) {
		node.title = "Zaznacz";
	}
	return node;
}

class Token {
	#node;
	#type;
	#value;

	constructor(type, value, clickable) {
		this.#node = createTokenNode(type, value, clickable);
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

	select() {
		selectNode(this.node);
	}

	setHover(other) {
		const nodes = [this.node, other.node];

		const highlight = (enabled, visibleNode) => (_) => {
			for (const node of nodes) {
				node.classList.toggle("hovered", enabled);
			}
			visibleNode?.scrollIntoView();
		};

		addEventListeners(this.node, {
			mouseover: highlight(true, other.node),
			mouseout: highlight(false),
		});
		addEventListeners(other.node, {
			mouseover: highlight(true, this.node),
			mouseout: highlight(false),
			click: this.select.bind(this),
		});
	}
}
