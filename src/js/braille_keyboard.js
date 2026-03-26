class BrailleKeyboard {
	#keys;

	keyPressed = new Signal();

	constructor(node, keyNames) {
		const keys = Array.from(node.getElementsByClassName("key"));
		this.#keys = zip(keys, keyNames).map((args) => new BrailleKey(...args));
	}

	keydown(keyName) {
		if (keyName === " ") {
			this.keyPressed.emit(brailleCharFromLetter(" "));
			return;
		}

		for (const key of this.#keys) {
			key.keydown(keyName);
		}
	}

	keyup(keyName) {
		for (const key of this.#keys) {
			key.keyup(keyName);
		}

		if (
			this.#keys.every((key) => !key.pressed) &&
			this.#keys.some((key) => key.wasPressed)
		) {
			const dots = this.#keys.map((key) => key.wasPressed);
			this.keyPressed.emit(brailleCharFromDots(dots));

			for (const key of this.#keys) {
				key.wasPressed = false;
			}
		}
	}
}
