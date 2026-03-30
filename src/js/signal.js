export class Signal {
	#subscribers;

	constructor() {
		this.#subscribers = [];
	}

	connect(subscriber) {
		this.#subscribers.push(subscriber);
	}

	emit(...args) {
		for (const subscriber of this.#subscribers) {
			subscriber(...args);
		}
	}
}
