class BrailleTextArea {
	#content;
	#tokens;

	valueChanged;
	keyDown;
	keyUp;

	constructor(node) {
		this.#content = node.querySelector(".content");
		this.#tokens = [];
		this.valueChanged = new Signal();
		this.keyDown = new Signal();
		this.keyUp = new Signal();

		addEventListeners(this.#content, {
			input: (_) => (this.value = this.value),
			keydown: (e) => this.keyDown.emit(e.key),
			keyup: (e) => this.keyUp.emit(e.key),
		});

		const clearBtn = node.querySelector(".clear-button");
		const copyBtn = node.querySelector(".copy-button");

		clearBtn.addEventListener("click", (_) => (this.value = ""));
		copyBtn.addEventListener("click", this.#copyValue.bind(this));
	}

	set value(value) {
		const filtered = filterString(value, isBrailleChar);
		const prevCaretPos = this.caretPosition;
		this.tokens = lex(filtered);
		const offset = filtered.length - value.length;
		if (document.activeElement === this.#content) {
			this.caretPosition = clamp(prevCaretPos + offset, 0, filtered.length);
		}
		this.valueChanged.emit(filtered, this.tokens);
	}

	get value() {
		return this.#content.textContent;
	}

	set tokens(value) {
		this.#tokens = value;
		const tokenNodes = value.map((t) => t.asNode());
		const lineBreak = document.createElement("br");
		this.#content.replaceChildren(...tokenNodes, lineBreak);
	}

	get tokens() {
		return this.#tokens;
	}

	set caretPosition(value) {
		setCaretPosition(this.#content, value);
	}

	get caretPosition() {
		return getCaretPosition(this.#content);
	}

	write(value) {
		const prevCaretPosision = this.caretPosition;
		const prevValueLength = this.value.length;
		this.value = withSubstr(this.value, value, prevCaretPosision);
		const offset = this.value.length - prevValueLength;
		this.caretPosition = prevCaretPosision + offset;
	}

	#copyValue() {
		navigator.clipboard.writeText(this.value);
	}
}
