const getById = (id) => document.getElementById(id);

const zip = (a, b) => a.map((elem, index) => [elem, b[index]]);

const pairwise = (arr) => zip(arr.slice(0, -1), arr.slice(1));

const first = (arr) => arr[0];

const last = (arr) => arr[arr.length - 1];

const sum = (arr) => arr.reduce((a, b) => a + b);

const setStorageItem = (key, value) =>
	localStorage.setItem(key, JSON.stringify(value));

const getStorageItem = (key) => JSON.parse(localStorage.getItem(key));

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
