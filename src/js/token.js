import { addEventListeners, createNode } from "./utils/node.js";
import { selectNode } from "./selection.js";

const createTokenNode = (type, textContent, clickable) =>
	createNode("span", {
		className: ["token", type].join(" "),
		textContent,
		...(clickable && { title: "Zaznacz" }),
	});

export class Token {
	#node;
	#type;
	#value;

	constructor(type, value, clickable = false) {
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
