const HOVERED_TOKEN_CLASS = "hovered";

const TokenType = Object.freeze({
	WORD: "WORD",
	NUMBER: "NUMBER",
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
	for (const [i, inputNode] of Object.entries(inputNodes)) {
		const outputNode = outputNodes[i];
		const nodes = [inputNode, outputNode];
		const hover = (state) => (_) =>
			nodes.forEach(toggleClass(state, HOVERED_TOKEN_CLASS));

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
