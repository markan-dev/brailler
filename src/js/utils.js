function getById(id) {
	return document.getElementById(id);
}

function zip(a, b) {
	return a.map((e, i) => [e, b[i]]);
}

function setStorageItem(key, value) {
	localStorage.setItem(key, JSON.stringify(value));
}

function getStorageItem(key) {
	return JSON.parse(localStorage.getItem(key));
}

function addEventListeners(node, listeners) {
	for (const [type, callback] of Object.entries(listeners)) {
		node.addEventListener(type, callback);
	}
}
