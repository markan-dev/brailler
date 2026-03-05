function clamp(value, min, max) {
	return Math.min(Math.max(value, min), max);
}

function withSubstr(text, substr, position) {
	return text.slice(0, position) + substr + text.slice(position);
}

function handleBtnClick(e) {
	if (["Enter", " "].includes(e.key)) {
		e.target.click();
		e.preventDefault();
	}
}

const toggleClass = (node, cls, includes) => {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
};
