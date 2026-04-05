export const getById = (id) => document.getElementById(id);

export const createNode = (tagName, attrs = {}) =>
	Object.assign(document.createElement(tagName), attrs);

export const addEventListeners = (node, listeners) =>
	Object.entries(listeners).forEach(([type, listener]) => {
		node.addEventListener(type, listener);
	});

export function matchNode(target, source, depth) {
	let node = source;
	for (let i = 0; i < depth && node; i++, node = node.parentElement) {
		if (node === target) {
			return true;
		}
	}
	return false;
}

export function childAt(node, position) {
	let offset = position;
	for (const child of node.children) {
		const childLength = child.textContent.length;
		if (childLength >= offset) {
			return [child, offset];
		}
		offset -= childLength;
	}
}
