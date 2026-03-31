import { first, last, pairwise, sum } from "./array_utils.js";
import { isBrailleChar } from "./braille_char.js";
import { getCaretPosition, setCaretPosition } from "./caret.js";
import { addEventListeners, createNode } from "./node_utils.js";
import { getSelections } from "./selection.js";
import { Signal } from "./signal.js";

export class BrailleTextArea {
	#node;
	#tokens;
	#parser;
	#filter;

	valueChanged = new Signal();
	blur = new Signal();
	keyDown = new Signal();
	keyUp = new Signal();

	constructor(node, value, parser, maxLength) {
		this.#node = node;
		this.#parser = parser;

		this.#filter = (value) =>
			value
				.split("")
				.filter((c) => isBrailleChar(c) || c === "\n")
				.slice(0, maxLength)
				.join("");

		addEventListeners(this.#node, {
			beforeinput: this.#handleBeforeInput.bind(this),
			blur: this.blur.emit.bind(this.blur),
			keydown: this.keyDown.emit.bind(this.keyDown),
			keyup: this.keyUp.emit.bind(this.keyUp),
		});

		this.value = value;
		this.caretPosition = value.length;
	}

	#handleBeforeInput(event) {
		event.preventDefault();
		switch (event.inputType) {
			case "deleteContentBackward":
				this.delete(-1);
				break;
			case "deleteContentForward":
				this.delete(1);
				break;
			case "insertFromPaste":
				navigator.clipboard
					.readText()
					.then(this.insert.bind(this))
					.catch(() => {});
				break;
		}
	}

	set value(value) {
		const filteredValue = this.#filter(value);
		this.tokens = this.#parser(filteredValue);
		this.valueChanged.emit(filteredValue);
	}

	get value() {
		return this.#node.innerText.slice(0, -1);
	}

	set parser(value) {
		this.#parser = value;
	}

	get parser() {
		return this.#parser;
	}

	set tokens(value) {
		this.#tokens = value;
		const tokenNodes = value.map((t) => t.node);
		const lineBreak = createNode("br");
		this.#node.replaceChildren(...tokenNodes, lineBreak);
	}

	get tokens() {
		return this.#tokens;
	}

	set caretPosition(value) {
		setCaretPosition(this.#node, value);
	}

	get caretPosition() {
		return getCaretPosition(this.#node);
	}

	get selections() {
		return getSelections(this.#node);
	}

	set isError(enabled) {
		this.#node.classList.toggle("error", enabled);
	}

	get isError() {
		return this.#node.classList.includes("error");
	}

	reflow() {
		const caretPosition = this.caretPosition;
		this.value = this.value;
		if (caretPosition !== null) {
			this.caretPosition = caretPosition;
		} else {
			this.caretPosition = this.value.length;
		}
	}

	delete(offset) {
		if (first(this.selections)?.length > 0) {
			this.insert("");
			return;
		}

		const caretPosition = this.caretPosition;
		const offsetLeft = Math.min(0, offset);
		const offsetRight = Math.max(0, offset);
		const newCaretPosition = Math.max(0, caretPosition + offsetLeft);

		this.value =
			this.value.slice(0, newCaretPosition) +
			this.value.slice(caretPosition + offsetRight);

		this.caretPosition = newCaretPosition;
	}

	insert(text) {
		const selections = this.selections;
		const caretPosition = this.caretPosition;
		const prevValueLength = this.value.length;
		const value = this.value;
		const tailPosition = last(selections)?.end ?? caretPosition;
		const midValue = pairwise(selections)
			.map(([a, b]) => value.slice(a.end, b.start))
			.join("");

		this.value = [
			value.slice(0, caretPosition),
			text,
			midValue,
			value.slice(tailPosition),
		].join("");

		const selectionLength = sum(selections.map((s) => s.length));
		const offset = this.value.length - prevValueLength + selectionLength;
		this.caretPosition = caretPosition + offset;
	}

	focus() {
		this.#node.focus();
	}
}
