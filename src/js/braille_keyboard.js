function createKeyNode() {
	const node = document.createElement("div");
	node.classList.add("key");
	return node;
}

class BrailleKeyboard {
	#keys;
	#keyMap;

	keyPressed = new Signal();

	constructor(node, keyNames, keyMap) {
		const keyNodes = keyNames.map(createKeyNode);
		node.append(...keyNodes);
		this.#keys = zip(keyNodes, keyNames).map(
			([node, keyName]) => new BrailleKey(node, keyName),
		);
		this.#keyMap = keyMap;
	}

	keydown(e) {
		if (Object.hasOwn(this.#keyMap, e.key)) {
			this.keyPressed.emit(this.#keyMap[e.key]);
			return;
		}

		for (const key of this.#keys) {
			key.keydown(e);
		}
	}

	keyup(e) {
		for (const key of this.#keys) {
			key.keyup(e);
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
