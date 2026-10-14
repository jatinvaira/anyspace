/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        surface: "#0b0f14",
        panel: "#121820",
        accent: "#5eead4",
      },
    },
  },
  plugins: [],
};
