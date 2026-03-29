function getSelectionRange() {
	const selection = window.getSelection();
	if (selection.rangeCount > 0) {
		return selection.getRangeAt(0);
	}
	const range = document.createRange();
	selection.addRange(range);
	return range;
}

function matchNode(target, source, depth) {
	node = source;
	for (let i = 0; i < depth; ++i) {
		if (node === target) {
			return true;
		}
		node = node?.parentElement;
	}
	return false;
}

function getCaretPosition(node) {
	const range = getSelectionRange();
	if (!matchNode(node, range.commonAncestorContainer, 3)) {
		return NaN;
	}
	const startRange = document.createRange();
	startRange.selectNodeContents(node);
	startRange.setEnd(range.startContainer, range.startOffset);
	return startRange.toString().length;
}

function setCaretPosition(node, offset) {
	const range = getSelectionRange();
	let [endContainer, endOffset] = findCaretNode(node, offset);
	if (endContainer.innerText.length === endOffset && endContainer.nextSibling) {
		endContainer = endContainer.nextSibling;
		endOffset = 0;
	}
	range.setEnd(endContainer, endOffset);
	endContainer.scrollIntoView();
	range.collapse();
}

function findCaretNode(node, offset) {
	let startOffset = offset;
	for (const child of node.children) {
		const childLength = child.innerText.length;
		if (childLength >= startOffset) {
			return [child, startOffset];
		}
		startOffset -= childLength;
	}
}
