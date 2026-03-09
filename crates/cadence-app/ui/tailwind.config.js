/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        bg: "#08080a",
        "bg-card": "#0f1012",
        "bg-hover": "#141518",
        "bg-active": "#1a1b1f",
        "bg-sidebar": "#0a0a0c",
        "bg-tab": "#0c0c0e",
        border: "#1e1f25",
        "border-active": "#2a2b33",
        "border-accent": "#c9a227",
        gold: "#c9a227",
        "gold-dim": "#8a7019",
        "gold-bg": "rgba(201,162,39,0.08)",
        "text-primary": "#d4d4d8",
        "text-dim": "#71717a",
        "text-muted": "#3f3f46",
        green: "#34d399",
        "green-bg": "rgba(52,211,153,0.08)",
        "green-border": "#1a5c35",
        red: "#f87171",
        "red-bg": "rgba(248,113,113,0.08)",
        "red-border": "#5c1a1a",
        purple: "#818cf8",
        "purple-bg": "rgba(129,140,248,0.08)",
        amber: "#f59e0b",
      },
      fontFamily: {
        mono: [
          "'SF Mono'",
          "'JetBrains Mono'",
          "'Fira Code'",
          "monospace",
        ],
      },
      keyframes: {
        blink: {
          "0%, 50%": { opacity: "1" },
          "51%, 100%": { opacity: "0" },
        },
      },
      animation: {
        blink: "blink 1s infinite",
      },
    },
  },
  plugins: [],
};
