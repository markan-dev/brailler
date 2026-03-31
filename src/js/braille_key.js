export class BrailleKey {
	#node;
	#pressed;
	#wasPressed;

	constructor(node, keyName) {
		node.textContent = keyName.toUpperCase();
		this.#node = node;
		this.#wasPressed = false;
	}

	set pressed(value) {
		this.#pressed = value;
		if (value) {
			this.wasPressed = true;
		}
	}

	get pressed() {
		return this.#pressed;
	}

	set wasPressed(value) {
		this.#wasPressed = value;
		this.#node.classList.toggle("active", value);
	}

	get wasPressed() {
		return this.#wasPressed;
	}
}
