const getById = (id) => document.getElementById(id);

const zip = (a, b) => a.map((elem, index) => [elem, b[index]]);

const setStorageItem = (key, value) =>
	localStorage.setItem(key, JSON.stringify(value));

const getStorageItem = (key) => JSON.parse(localStorage.getItem(key));

const addEventListeners = (node, listeners) =>
	Object.entries(listeners).forEach(([type, listener]) => {
		node.addEventListener(type, listener);
	});
