const TokenType = Object.freeze({
	WORD: "WORD",
	NUMBER: "NUMBER",
	WHITESPACE: "WHITESPACE",
	OPERATOR: "OPERATOR",
	PUNCTATION: "PUNCTATION",
	PARENTHESIS: "PARENTHESIS",
	UNKNOWN: "UNKNOWN",
});

class Token {
	type;
	value;

	constructor(type, value) {
		this.type = type;
		this.value = value;
	}
}

function createTokenNode(t) {
	const node = document.createElement("span");
	node.textContent = t.value;
	node.classList.add("token", t.type);
	return node;
}

function createTokenNodes(inputTokens, outputTokens) {
	const inputNodes = inputTokens.map(createTokenNode);
	const outputNodes = outputTokens.map(createTokenNode);

	for (const [inputNode, outputNode] of zip(inputNodes, outputNodes)) {
		const nodes = [inputNode, outputNode];
		const hover = (includes) => (_) => {
			for (const node of nodes) toggleClass(node, "hovered", includes);
		};

		for (const node of nodes) {
			node.addEventListener("mouseover", hover(true));
			node.addEventListener("mouseout", hover(false));
		}
	}

	return [inputNodes, outputNodes].map(withBr);
}

function withBr(nodes) {
	return [...nodes, document.createElement("br")];
}
