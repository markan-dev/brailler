function handleBtnClick(e) {
	if (["Enter", " "].includes(e.key)) {
		e.target.click();
		e.preventDefault();
	}
}

const toggleClass = (includes, cls) => (node) => {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
};
