function getCaretPosition(node) {
	const range = getSelectionRange();
	const startRange = document.createRange();
	startRange.selectNodeContents(node);
	startRange.setEnd(range.startContainer, range.startOffset);
	return startRange.toString().length;
}

function getSelectionLength(node) {
	const range = getSelectionRange();
	return range.toString().length;
}

function getSelectionRange() {
	const selection = window.getSelection();
	if (selection.rangeCount > 0) {
		return selection.getRangeAt(0);
	}
	const range = document.createRange();
	selection.addRange(range);
	return range;
}

function setCaretPosition(node, offset) {
	const range = getSelectionRange();
	const [startContainer, startOffset] = findCaretNode(node, offset);
	range.setEnd(startContainer, startOffset);

	range.collapse();
}

function findCaretNode(node, offset) {
	let startOffset = offset;
	let startContainer = node;
	for (const child of node.childNodes) {
		startContainer = child;
		const childLength = child.textContent.length;
		if (
			childLength > startOffset ||
			(childLength === startOffset && node.lastChild === child)
		) {
			break;
		}
		startOffset -= childLength;
	}

	return [startContainer.firstChild ?? startContainer, startOffset];
}
