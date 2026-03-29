class BrailleKey {
	#node;
	#wasPressed;

	name;
	pressed;

	constructor(node, name) {
		this.#node = node;
		this.#node.textContent = name.toUpperCase();
		this.#wasPressed = false;

		this.name = name.toLowerCase();
		this.pressed = false;
	}

	set wasPressed(value) {
		this.#wasPressed = value;
		this.#node.classList.toggle("active", value);
	}

	get wasPressed() {
		return this.#wasPressed;
	}

	keydown(e) {
		if (e.key.toLowerCase() === this.name) {
			this.pressed = true;
			this.wasPressed = true;
		}
	}

	keyup(e) {
		if (e.key.toLowerCase() === this.name) {
			this.pressed = false;
		}
	}
}
