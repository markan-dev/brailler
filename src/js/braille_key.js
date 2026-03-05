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
}
