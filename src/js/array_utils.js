export const zip = (a, b) => a.map((elem, index) => [elem, b[index]]);

export const pairwise = (arr) => zip(arr.slice(0, -1), arr.slice(1));

export const first = (arr) => arr[0];

export const last = (arr) => arr[arr.length - 1];

export const sum = (arr) => arr.reduce((a, b) => a + b);
