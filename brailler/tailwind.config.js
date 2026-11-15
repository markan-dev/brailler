module.exports = {
  darkMode: "class",
  safelist: ["dark"],
	content: [
	  "src/**/*.rs",
	  "../yew-cmp/src/**/*.rs",
	  "index.html"
	],
  theme: {
    extend: {
      colors: {
        background: "hsl(var(--background))",
        foreground: "hsl(var(--foreground))",

        primary: "hsl(var(--primary))",
        secondary: "hsl(var(--secondary))",

        muted: "hsl(var(--muted))",
        accent: "hsl(var(--accent))",
        danger: "hsl(var(--danger))"
      },
    },
  },
  plugins: [],
}
