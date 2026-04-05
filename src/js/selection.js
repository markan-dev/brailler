import { matchNode } from "./utils/node.js";

export function getSelections(node) {
	const selection = window.getSelection();
	const length = selection.rangeCount;
	return Array.from({ length }, (_, i) => selection.getRangeAt(i))
		.filter((range) => matchNode(node, range.commonAncestorContainer, 3))
		.map((range) => new Selection(node, range));
}

export function selectNode(node) {
	const range = document.createRange();
	range.selectNodeContents(node);
	selectRange(range);
}

export function selectRange(range) {
	const selection = window.getSelection();
	selection.removeAllRanges();
	selection.addRange(range);
}

export class Selection {
	#position;
	#length;

	constructor(node, range) {
		const startRange = document.createRange();
		startRange.selectNodeContents(node);
		startRange.setEnd(range.startContainer, range.startOffset);
		this.#position = startRange.toString().length;
		this.#length = range.toString().length;
	}

	get start() {
		return this.#position;
	}

	get length() {
		return this.#length;
	}

	get end() {
		return this.#position + this.#length;
	}
}
