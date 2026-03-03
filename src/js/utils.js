function setChildrenNodes(node, children) {
	node.innerHTML = "";
	children.forEach((c) => {
		node.appendChild(c);
	});
}

const toggleClass = (includes, cls) => (node) => {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
};
