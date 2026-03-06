class BrailleKey {
	#dot;
	#wasPressed;

	constructor(name, dot) {
		this.name = name;
		this.#dot = dot;

		this.pressed = false;
		this.#wasPressed = false;

		this.#dot.title = this.name;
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

function createBrailleKeys(keyNames) {
	const display = document.getElementById("braille-input-display");
	const dots = Array.from(display.getElementsByClassName("dot"));
	return zip(keyNames, dots).map(([key, dot]) => new BrailleKey(key, dot));
}
