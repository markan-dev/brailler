class BrailleTextArea {
	#node;
	#tokens;
	#lexer;
	#filter;
	#clipboard;

	valueChanged = new Signal();
	keyDown = new Signal();
	keyUp = new Signal();

	constructor(node, maxLength, value, lexer) {
		this.#node = node;
		this.#tokens = [];
		this.#lexer = lexer;
		this.#clipboard = "";

		this.#filter = (value) =>
			value
				.split("")
				.filter((c) => isBrailleChar(c) || c === "\n")
				.slice(0, maxLength)
				.join("");

		addEventListeners(this.#node, {
			beforeinput: this.#handleBeforeInput.bind(this),
			keydown: this.#handleKeyDown.bind(this),
			keyup: this.#handleKeyUp.bind(this),
		});

		this.value = value;
		this.caretPosition = value.length;
	}

	#handleKeyDown(e) {
		this.keyDown.emit(e.key);
		const isMod = e.ctrlKey || e.metaKey;
		if (isMod && e.key === "c") {
			this.#clipboard = this.selection;
		}
	}

	#handleKeyUp(e) {
		this.keyUp.emit(e.key);
	}

	#handleBeforeInput(e) {
		e.preventDefault();
		switch (e.inputType) {
			case "insertParagraph":
				this.insert("\n");
				break;
			case "deleteContentBackward":
				this.delete(-1);
				break;
			case "deleteContentForward":
				this.delete(1);
				break;
			case "insertFromPaste":
				this.insert(this.#clipboard);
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

	reflow() {
		const caretPosition = this.caretPosition;
		this.value = this.value;
		if (Number.isNaN(caretPosition)) {
			this.caretPosition = this.value.length;
		} else {
			this.caretPosition = caretPosition;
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
