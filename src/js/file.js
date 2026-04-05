import { createNode } from "./utils/node.js";

export function downloadFile(filename, type, content) {
	const file = new Blob([content], { type });
	const href = URL.createObjectURL(file);
	const link = createNode("a", {
		href,
		download: filename,
	});
	link.click();
	URL.revokeObjectURL(href);
}
