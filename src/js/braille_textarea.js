class BrailleTextArea {
	#node;
	#tokens;
	#lexer;
	#filter;

	valueChanged = new Signal();
	keyDown = new Signal();
	keyUp = new Signal();

	constructor(node, maxLength, value, lexer) {
		this.#node = node;
		this.#tokens = [];

		this.#filter = (value) =>
			value
				.split("")
				.filter((c) => isBrailleChar(c) || c === "\n")
				.slice(0, maxLength)
				.join("");

		this.lexer = lexer;
		this.value = value;
		this.caretPosition = value.length;

		addEventListeners(this.#node, {
			beforeinput: this.#handleBeforeInput.bind(this),
			input: this.#handleInput.bind(this),
			keydown: (e) => this.keyDown.emit(e.key),
			keyup: (e) => this.keyUp.emit(e.key),
		});
	}

	#handleBeforeInput(e) {
		if (e.inputType === "insertText") {
			e.preventDefault();
		} else if (
			e.inputType === "deleteContentBackward" &&
			this.value.length > 0 &&
			this.caretPosition === this.value.length
		) {
			this.value = this.value.slice(0, -Math.max(1, this.selectionLength));
			this.caretPosition = this.value.length;
			e.preventDefault();
		}
	}

	#handleInput(_) {
		const prevCaretPosition = this.caretPosition;
		const prevValueLength = this.value.length;

		this.value = this.value;

		const offset = this.value.length - prevValueLength;
		this.caretPosition = prevCaretPosition + offset;
	}

	set value(value) {
		const filteredValue = this.#filter(value);
		this.tokens = this.#lexer(filteredValue);
		this.valueChanged.emit(filteredValue);
	}

	get value() {
		return this.#node.innerText.slice(0, -1);
	}

	set lexer(value) {
		this.#lexer = value;
	}

	get lexer() {
		return this.#lexer;
	}

	set tokens(value) {
		this.#tokens = value;
		const tokenNodes = value.map((t) => t.node);
		const lineBreak = document.createElement("br");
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

	get selectionLength() {
		return getSelectionLength(this.#node);
	}

	write(value) {
		const caretPosition = this.caretPosition;
		const prevValueLength = this.value.length;
		const selectionLength = this.selectionLength;

		this.value =
			this.value.slice(0, caretPosition) +
			value +
			this.value.slice(caretPosition + selectionLength);

		const offset = this.value.length - prevValueLength;
		this.caretPosition = caretPosition + offset + selectionLength;
	}

	focus() {
		this.#node.focus();
	}
}
