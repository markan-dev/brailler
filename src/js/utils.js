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

function handleBtnClick(e) {
	if (["Enter", " "].includes(e.key)) {
		e.target.click();
		e.preventDefault();
	}
}

function toggleClass(node, cls, includes) {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
}

function readMatching(input, pos, regex) {
	let value = input[pos++];
	while (pos < input.length && regex.test(input[pos])) {
		value += input[pos++];
	}
	return value;
}
