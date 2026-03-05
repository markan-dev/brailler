class BrailleKey {
	#dot;
	#wasPressed;

	constructor(name, dot) {
		this.name = name;
		this.pressed = false;
		this.#wasPressed = false;
		this.#dot = dot;
	}

	set wasPressed(value) {
		this.#wasPressed = value;
		toggleClass(this.#dot, "active", value);
	}

	get wasPressed() {
		return this.#wasPressed;
	}

	reset() {
		this.pressed = false;
		this.wasPressed = false;
	}

	keydown(keyName) {
		if (keyName === this.name) {
			this.pressed = true;
			this.wasPressed = true;
		}
	}

	keyup(keyName) {
		if (keyName === this.name) {
			this.pressed = false;
		}
	}
}
