function clamp(value, min, max) {
	return Math.min(Math.max(value, min), max);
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
