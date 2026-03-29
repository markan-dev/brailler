const storage = {
	get textAreaValue() {
		return getStorageItem("textAreaValue") ?? "";
	},

	set textAreaValue(value) {
		setStorageItem("textAreaValue", value);
	},

	get notation() {
		const notation = getStorageItem("notation");
		if (isEnumValue(notation, BrailleNotation)) {
			return notation;
		}
		return BrailleNotation.LITERARY;
	},

	set notation(value) {
		setStorageItem("notation", value);
	},
};
