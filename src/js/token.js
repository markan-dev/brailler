class Token {
	type;
	value;

	constructor(type, value) {
		this.type = type;
		this.value = value;
	}

	asNode() {
		const node = document.createElement("span");
		node.textContent = this.value;
		node.classList.add("token", this.type);
		return node;
	}
}
