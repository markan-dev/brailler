function createKeyNode(keyName) {
	const node = document.createElement("div");
	node.classList.add("key");
	node.textContent = keyName.toUpperCase();
	return node;
}

const MODIFIERS = ["altKey", "shiftKey", "metaKey", "ctrlKey"];

class BrailleKeyboard {
	#keysByName;
	#keys;
	#keyMap;
	#invalidKeyNames;

	keyPressed = new Signal();
	inputError = new Signal();
	inputErrorCanceled = new Signal();

	constructor(node, keyNames, keyMap, invalidKeyNames) {
		const keyNodes = keyNames.map(createKeyNode);
		node.append(...keyNodes);
		this.#keys = keyNodes.map((node) => new BrailleKey(node));
		this.#keysByName = Object.fromEntries(zip(keyNames, this.#keys));
		this.#keyMap = keyMap;
		this.#invalidKeyNames = invalidKeyNames;
	}

	#eventKey(event) {
		return this.#keysByName[event.key.toLowerCase()];
	}

	handleKeyDown(event) {
		if (Object.hasOwn(this.#keyMap, event.key)) {
			this.keyPressed.emit(this.#keyMap[event.key]);
			this.cancelError();
			return;
		}

		const key = this.#eventKey(event);
		if (key) {
			key.pressed = true;
			this.cancelError();
			return;
		}

		const modStates = MODIFIERS.map((attrName) => event[attrName]);
		if (
			this.#invalidKeyNames.includes(event.key.toLowerCase()) &&
			modStates.every((enabled) => !enabled)
		) {
			this.inputError.emit(`'${event.key}' to nie ten klawisz!`);
		}
	}

	handleKeyUp(event) {
		const key = this.#eventKey(event);
		if (key) {
			key.pressed = false;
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

	cancelError() {
		this.inputErrorCanceled.emit();
	}
}
