document.addEventListener("DOMContentLoaded", main);

function getInputValue() {
	return getStorageItem("inputValue") ?? "";
}

function getInputMode() {
	const mode = getStorageItem("inputMode");
	const validValues = Object.values(InputMode);
	return validValues.includes(mode) ? mode : InputMode.BLACKPRINT;
}

function main() {
	const config = {
		inputValue: getInputValue(),
		inputMode: getInputMode(),
		storeInputValue: setStorageItem.bind(null, "inputValue"),
		storeInputMode: setStorageItem.bind(null, "inputMode"),
		brailleKeyNames: ["f", "d", "s", "j", "k", "l"],
	};

	new App(config);
}
