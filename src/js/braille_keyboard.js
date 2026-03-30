import { zip } from "./array_utils.js";
import { brailleCharFromDots } from "./braille_char.js";
import { BrailleKey } from "./braille_key.js";
import { createNode } from "./node_utils.js";
import { Signal } from "./signal.js";

const createKeyNode = (keyName) =>
	createNode("div", {
		className: "key",
		textContent: keyName.toUpperCase(),
	});

const MODIFIERS = ["altKey", "shiftKey", "metaKey", "ctrlKey"];

export class BrailleKeyboard {
	#keysByName;
	#keyMap;
	#invalidKeyNames;

	keyPressed = new Signal();
	inputError = new Signal();
	inputErrorCanceled = new Signal();

	constructor(node, keyNames, keyMap, invalidKeyNames) {
		const keyNodes = keyNames.map(createKeyNode);
		node.append(...keyNodes);
		const keys = keyNodes.map((node) => new BrailleKey(node));
		this.#keysByName = new Map(zip(keyNames, keys));
		this.#keyMap = new Map(Object.entries(keyMap));
		this.#invalidKeyNames = new Set(invalidKeyNames);
	}

	handleKeyDown(event) {
		if (this.#keyMap.has(event.key)) {
			const char = this.#keyMap.get(event.key);
			this.keyPressed.emit(char);
			this.cancelError();
			return;
		}

		const key = event.key.toLowerCase();
		if (this.#keysByName.has(key)) {
			this.#keysByName.get(key).pressed = true;
			this.cancelError();
			return;
		}

		if (
			this.#invalidKeyNames.has(key) &&
			MODIFIERS.every((mod) => !event[mod])
		) {
			this.inputError.emit(`'${event.key}' to nie ten klawisz!`);
		}
	}

	handleKeyUp(event) {
		const key = event.key.toLowerCase();
		if (this.#keysByName.has(key)) {
			this.#keysByName.get(key).pressed = false;
		}

		const keys = Array.from(this.#keysByName.values());
		if (
			keys.every((key) => !key.pressed) &&
			keys.some((key) => key.wasPressed)
		) {
			const dots = keys.map((key) => key.wasPressed);
			const char = brailleCharFromDots(dots);
			this.keyPressed.emit(char);

			for (const key of keys) {
				key.wasPressed = false;
			}
		}
	}

	cancelError() {
		this.inputErrorCanceled.emit();
	}
}
