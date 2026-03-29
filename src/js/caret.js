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
	const end = findCaretNode(node, offset);
	range.setEnd(...end);
	range.collapse();
}

function findCaretNode(node, offset) {
	let startOffset = offset;
	for (const child of node.children) {
		const childLength = child.textContent.length;
		if (childLength > startOffset) {
			return [child.firstChild, startOffset];
		}
		startOffset -= childLength;
	}
	return [node, offset];
}
