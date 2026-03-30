const getById = (id) => document.getElementById(id);

const createNode = (tagName, attrs = {}) =>
	Object.assign(document.createElement(tagName), attrs);

const addEventListeners = (node, listeners) =>
	Object.entries(listeners).forEach(([type, listener]) => {
		node.addEventListener(type, listener);
	});

function matchNode(target, source, depth) {
	let node = source;
	for (let i = 0; i < depth && node; i++, node = node.parentElement) {
		if (node === target) {
			return true;
		}
	}
	return false;
}

function childAt(node, position) {
	let offset = position;
	for (const child of node.children) {
		const childLength = child.textContent.length;
		if (childLength >= offset) {
			return [child, offset];
		}
		offset -= childLength;
	}
}
