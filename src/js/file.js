function exportAsBRF(text) {
	downloadFile("output.brf", "text/plain", translateToBRF(text));
}

function downloadFile(filename, type, content) {
	const link = document.createElement("a");
	const file = new Blob([content], { type });
	link.href = URL.createObjectURL(file);
	link.download = filename;
	link.click();
	URL.revokeObjectURL(link.href);
}

function translateToBRF(text) {
	return text;
}
