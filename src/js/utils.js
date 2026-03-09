function clamp(value, min, max) {
	return Math.min(Math.max(value, min), max);
}

function zip(a, b) {
	return a.map((e, i) => [e, b[i]]);
}

function withSubstr(text, substr, position) {
	return text.slice(0, position) + substr + text.slice(position);
}

function filterString(str, filter) {
	return str.split("").filter(filter).join("");
}

function setStorageItem(key, value) {
	localStorage.setItem(key, JSON.stringify(value));
}

function getStorageItem(key) {
	return JSON.parse(localStorage.getItem(key));
}

function setClass(node, cls, includes) {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
}

function addEventListeners(node, listeners) {
	for (const [type, callback] of Object.entries(listeners)) {
		node.addEventListener(type, callback);
	}
}
