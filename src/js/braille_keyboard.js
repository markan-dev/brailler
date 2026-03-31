import { zip } from "./array_utils.js";
import { brailleCharFromDots } from "./braille_char.js";
import { BrailleKey } from "./braille_key.js";
import { Signal } from "./signal.js";

const MODIFIERS = ["altKey", "shiftKey", "metaKey", "ctrlKey"];

export class BrailleKeyboard {
	#brailleKeys;
	#keyMap;
	#deleteKeyMap;
	#invalidKeyNames;

	charInserted = new Signal();
	charDeleted = new Signal();
	inputError = new Signal();
	inputErrorCanceled = new Signal();

	constructor(node, config) {
		const { keyNames, keyMap, deleteKeyMap, invalidKeyNames } = config;
		const keyNodes = Array.from(node.querySelectorAll(".key"));
		const keys = zip(keyNodes, keyNames).map((args) => new BrailleKey(...args));
		this.#brailleKeys = new Map(zip(keyNames, keys));
		this.#keyMap = new Map(Object.entries(keyMap));
		this.#deleteKeyMap = new Map(Object.entries(deleteKeyMap));
		this.#invalidKeyNames = new Set(invalidKeyNames);
	}

	handleKeyDown(event) {
		const key = event.key.toLowerCase();

		if (this.#keyMap.has(key)) {
			this.charInserted.emit(this.#keyMap.get(key));
			this.cancelError();
			return;
		}

		if (this.#deleteKeyMap.has(key)) {
			this.charDeleted.emit(this.#deleteKeyMap.get(key));
			this.cancelError();
			return;
		}

		if (this.#brailleKeys.has(key)) {
			this.#brailleKeys.get(key).pressed = true;
			this.cancelError();
			return;
		}

		if (
			this.#invalidKeyNames.has(key) &&
			MODIFIERS.every((mod) => !event[mod])
		) {
			this.inputError.emit(`${event.key.toUpperCase()} to zły klawisz!`);
		}
	}

	handleKeyUp(event) {
		const key = event.key.toLowerCase();
		if (this.#brailleKeys.has(key)) {
			this.#brailleKeys.get(key).pressed = false;
		}

		const keys = Array.from(this.#brailleKeys.values());
		if (
			keys.every((key) => !key.pressed) &&
			keys.some((key) => key.wasPressed)
		) {
			const dots = keys.map((key) => key.wasPressed);
			const char = brailleCharFromDots(dots);
			this.charInserted.emit(char);

			for (const key of keys) {
				key.wasPressed = false;
			}
		}
	}

	cancelError() {
		this.inputErrorCanceled.emit();
	}
}
