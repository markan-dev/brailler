class BrailleKeyboard {
	#keys;

	keyPressed;

	constructor(keyDisplay, keyNames) {
		const dots = Array.from(keyDisplay.getElementsByClassName("dot"));
		this.#keys = zip(keyNames, dots).map((args) => new BrailleKey(...args));
		this.keyPressed = new Signal();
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
