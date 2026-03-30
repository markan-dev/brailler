function getCaretPosition(node) {
	const selections = getSelections(node);
	return first(selections)?.start;
}

function setCaretPosition(node, offset) {
	let [caretNode, caretOffset] = childAt(node, offset);
	if (caretNode.textContent.length === caretOffset && caretNode.nextSibling) {
		caretNode = caretNode.nextSibling;
		caretOffset = 0;
	}
	const range = document.createRange();
	range.setEnd(caretNode, caretOffset);
	range.collapse();
	selectRange(range);
	caretNode.scrollIntoView();
}
