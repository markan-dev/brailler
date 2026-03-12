class BrailleTextArea {
	#node;
	#tokens;
	#lexer;

	valueChanged;
	keyDown;
	keyUp;

	constructor(node, maxLength, lexer) {
		this.#node = node;
		this.#tokens = [];
		this.#lexer = (value) =>
			lexer(
				value
					.split("")
					.filter((c) => isBrailleChar(c) || c === "\n")
					.slice(0, maxLength)
					.join(""),
			);

		this.valueChanged = new Signal();
		this.keyDown = new Signal();
		this.keyUp = new Signal();

		addEventListeners(this.#node, {
			beforeinput: disableInput,
			input: (_) => (this.value = this.value),
			keydown: (e) => this.keyDown.emit(e.key),
			keyup: (e) => this.keyUp.emit(e.key),
		});
	}

	set value(value) {
		const prevCaretPosition = this.caretPosition;
		const prevValueLength = this.value.length;
		this.tokens = this.#lexer(value);
		if (this.hasFocus()) {
			const offset = this.value.length - prevValueLength;
			this.caretPosition = prevCaretPosition + offset;
		}
		this.valueChanged.emit(this.value);
	}

	get value() {
		return this.#node.textContent;
	}

	set tokens(value) {
		this.#tokens = value;
		const tokenNodes = value.map((t) => t.asNode());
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

	write(value) {
		this.value = withSubstr(this.value, value, this.caretPosition);
	}

	hasFocus() {
		return this.#node === document.activeElement;
	}
}
