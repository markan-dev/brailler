function selectionOffset(container, carretNode, offset) {
	if (carretNode.nodeType === Node.TEXT_NODE) {
		carretNode = carretNode.parentNode;
	}

	if (carretNode === container) {
		return offset;
	}

	let index = 0;

	for (const child of container.children) {
		if (child === carretNode) {
			return index + offset;
		}
		index += child.textContent.length;
	}

	return null;
}

function getCarretOffset(node) {
	const selection = window.getSelection();
	if (selection.rangeCount === 0) {
		return null;
	}

	const range = selection.getRangeAt(0);

	const start = selectionOffset(node, range.startContainer, range.startOffset);
	const end = selectionOffset(node, range.endContainer, range.endOffset);

	if ([start, end].some((i) => i === null)) {
		return null;
	}

	return Math.max(start, end);
}

function setCarretOffset(node, offset) {
	let carretOffset = offset;
	let carretNode = node;
	for (const child of node.children) {
		carretNode = child;
		const childLength = child.textContent.length;
		if (childLength >= carretOffset) {
			break;
		}
		carretOffset -= childLength;
	}

	setSelection(carretNode, carretOffset);
}

function setSelection(carretNode, carretOffset) {
	const selection = window.getSelection();
	const range = document.createRange();
	range.setStart(carretNode, carretOffset);
	range.collapse(true);
	selection.removeAllRanges();
	selection.addRange(range);
}
