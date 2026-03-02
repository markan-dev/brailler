function setChildrenNodes(node, children) {
	node.innerHTML = "";
	children.forEach((c) => {
		node.appendChild(c);
	});
}

function toggleClass(node, includes, cls) {
	if (includes) {
		node.classList.add(cls);
	} else {
		node.classList.remove(cls);
	}
}
