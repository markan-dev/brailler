class BrailleTextArea {
	#node;
	#tokens;
	#lexer;
	#filter;

	valueChanged = new Signal();
	blur = new Signal();
	keyDown = new Signal();
	keyUp = new Signal();

	constructor(node, value, lexer, maxLength) {
		this.#node = node;
		this.#lexer = lexer;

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

	get selection() {
		const range = getSelectionRange();
		return range.toString();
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
		if (!Number.isNaN(caretPosition)) {
			this.caretPosition = caretPosition;
		} else {
			this.caretPosition = this.value.length;
		}
	}

	delete(offset) {
		if (this.selection) {
			this.insert("");
			return;
		}

		const caretPosition = Math.max(0, this.caretPosition + Math.min(0, offset));

		this.value =
			this.value.slice(0, caretPosition) +
			this.value.slice(this.caretPosition + Math.max(0, offset));

		this.caretPosition = caretPosition;
	}

	insert(text) {
		const caretPosition = this.caretPosition + this.selection.length;
		const prevValueLength = this.value.length;

		this.value =
			this.value.slice(0, this.caretPosition) +
			text +
			this.value.slice(caretPosition);

		const offset = this.value.length - prevValueLength;
		this.caretPosition = caretPosition + offset;
	}

	focus() {
		this.#node.focus();
	}
}
