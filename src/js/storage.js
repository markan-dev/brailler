import { BrailleNotation } from "./braille/notation.js";
import { isEnumValue } from "./enum.js";

const setStorageItem = (key, value) =>
	localStorage.setItem(key, JSON.stringify(value));

const getStorageItem = (key) => JSON.parse(localStorage.getItem(key));

export class Storage {
	get textAreaValue() {
		return getStorageItem("textAreaValue") ?? "";
	}

	set textAreaValue(value) {
		setStorageItem("textAreaValue", value);
	}

	get notation() {
		const notation = getStorageItem("notation");
		if (isEnumValue(notation, BrailleNotation)) {
			return notation;
		}
		return BrailleNotation.LITERARY;
	}

	set notation(value) {
		setStorageItem("notation", value);
	}
}
