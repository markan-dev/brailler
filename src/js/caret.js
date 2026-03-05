function getCaretPosition(node) {
	const range = getSelectionRange();
	range.collapse();
	const startRange = document.createRange();
	startRange.selectNodeContents(node);
	startRange.setEnd(range.startContainer, range.startOffset);
	return startRange.toString().length;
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

	if (offset === node.textContent.length) {
		range.selectNodeContents(node);
	} else {
		const [startContainer, startOffset] = findCaretNode(node, offset);
		range.setEnd(startContainer, startOffset);
	}

	range.collapse();
}

function findCaretNode(node, offset) {
	let startOffset = offset;
	let startContainer = node;
	for (const child of node.children) {
		startContainer = child;
		const childLength = child.textContent.length;
		if (childLength >= startOffset) {
			break;
		}
		startOffset -= childLength;
	}

	return [startContainer.firstChild ?? startContainer, startOffset];
}
