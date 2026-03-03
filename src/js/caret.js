function getCaretOffset(node) {
	const selection = window.getSelection();
	const range = selection.getRangeAt(0);
	range.collapse();
	const absoluteRange = document.createRange();
	absoluteRange.selectNodeContents(node);
	absoluteRange.setEnd(range.startContainer, range.startOffset);
	return absoluteRange.toString().length;
}

function setCaretOffset(node, offset) {
	if (offset === node.textContent.length) {
		const selection = document.getSelection();
		const range = selection.getRangeAt(0);
		range.selectNodeContents(node);
		range.collapse();
		return;
	}

	let caretOffset = offset;
	let caretNode = node;
	for (const child of node.children) {
		caretNode = child;
		const childLength = child.textContent.length;
		if (childLength >= caretOffset) {
			break;
		}
		caretOffset -= childLength;
	}

	setSelection(caretNode.firstChild ?? caretNode, caretOffset);
}

function setSelection(node, offset) {
	const selection = window.getSelection();
	const range = selection.getRangeAt(0);
	range.setEnd(node, offset);
	range.collapse();
}
