class BrailleKey {
	#node;
	#wasPressed;

	constructor(node, name) {
		this.#node = node;
		this.name = name.toLowerCase();

		this.pressed = false;
		this.#wasPressed = false;

		this.#node.textContent = this.name.toUpperCase();
	}

	set wasPressed(value) {
		this.#wasPressed = value;
		setClass(this.#node, "active", value);
	}

	get wasPressed() {
		return this.#wasPressed;
	}

	reset() {
		this.pressed = false;
		this.wasPressed = false;
	}

	keydown(keyName) {
		if (keyName.toLowerCase() === this.name) {
			this.pressed = true;
			this.wasPressed = true;
		}
	}

	keyup(keyName) {
		if (keyName.toLowerCase() === this.name) {
			this.pressed = false;
		}
	}
}
