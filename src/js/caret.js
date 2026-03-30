function matchNode(target, source, depth) {
	let node = source;
	for (let i = 0; i < depth && node; i++, node = node.parentElement) {
		if (node === target) {
			return true;
		}
	}
	return false;
}

function isNodeRange(node, range) {
	return matchNode(node, range.commonAncestorContainer, 3);
}

function getCaretPosition(node) {
	const selection = window.getSelection();
	if (selection.rangeCount === 0) {
		return null;
	}
	const range = selection.getRangeAt(0);
	if (!isNodeRange(node, range)) {
		return null;
	}
	return new Selection(node, range).start;
}

function getSelections(node) {
	const selection = window.getSelection();
	const length = selection.rangeCount;
	return Array.from({ length }, (_, i) => selection.getRangeAt(i))
		.filter((range) => isNodeRange(node, range))
		.map((range) => new Selection(node, range));
}

function createSelectionRange() {
	if (selection.rangeCount > 0) {
		return selection.getRangeAt(0);
	}
	const range = document.createRange();
	selection.addRange(range);
	return range;
}

function setCaretPosition(node, offset) {
	let [caretNode, caretOffset] = findCaretNode(node, offset);
	if (caretNode.textContent.length === caretOffset && caretNode.nextSibling) {
		caretNode = caretNode.nextSibling;
		caretOffset = 0;
	}
	const range = document.createRange();
	range.setEnd(caretNode, caretOffset);
	range.collapse();
	const selection = window.getSelection();
	selection.removeAllRanges();
	selection.addRange(range);
	caretNode.scrollIntoView();
}

function findCaretNode(node, offset) {
	let startOffset = offset;
	for (const child of node.children) {
		const childLength = child.textContent.length;
		if (childLength >= startOffset) {
			return [child, startOffset];
		}
		startOffset -= childLength;
	}
}
