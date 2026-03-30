const zip = (a, b) => a.map((elem, index) => [elem, b[index]]);

const pairwise = (arr) => zip(arr.slice(0, -1), arr.slice(1));

const first = (arr) => arr[0];

const last = (arr) => arr[arr.length - 1];

const sum = (arr) => arr.reduce((a, b) => a + b);
