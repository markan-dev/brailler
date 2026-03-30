export function cycleEnum(value, type) {
	const enumValues = Object.values(type);
	const index = enumValues.indexOf(value);
	return enumValues[(index + 1) % enumValues.length];
}

export function isEnumValue(value, type) {
	return Object.values(type).includes(value);
}
