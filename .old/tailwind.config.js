/** @type {import('tailwindcss').Config} */
module.exports = {
    content: ["./src/**/*.{rs,html}"],
    safelist: [
        // Gradients
        "bg-gradient-to-br",
        "bg-gradient-to-r",
        "bg-gradient-to-b",
        "bg-gradient-to-t",
        "bg-gradient-to-l",
        "bg-gradient-to-tr",
        "bg-gradient-to-tl",
        "bg-gradient-to-bl",
        // Primary gradient colors
        "from-primary-50",
        "from-primary-100",
        "from-primary-200",
        "from-primary-300",
        "from-primary-400",
        "from-primary-500",
        "from-primary-600",
        "from-primary-700",
        "to-primary-50",
        "to-primary-100",
        "to-primary-200",
        "to-primary-300",
        "to-primary-400",
        "to-primary-500",
        "to-primary-600",
        "to-primary-700",
        "via-primary-500",
        "via-white",
        // Secondary gradient colors
        "from-secondary-50",
        "from-secondary-100",
        "from-secondary-800",
        "from-secondary-900",
        "to-secondary-50",
        "to-secondary-100",
        "to-secondary-800",
        "to-secondary-900",
        "via-secondary-50",
        // Shadow colors
        "shadow-primary-500/25",
        "shadow-primary-500/30",
        "shadow-primary-500/40",
        "shadow-primary-600/25",
        "shadow-primary-600/40",
        // Hover shadows
        "hover:shadow-primary-500/40",
        "hover:shadow-primary-600/40",
        // Blur effects
        "blur-3xl",
        "blur-2xl",
        // Backdrop
        "backdrop-blur-sm",
        "backdrop-blur",
        // Opacity variations
        "opacity-30",
        "opacity-50",
        // Ring colors
        "ring-primary-500",
        // Additional needed classes
        "group-hover:scale-110",
        "group-hover:shadow-primary-500/40",
    ],
    theme: {
        extend: {
            colors: {
                // Brand colors
                primary: {
                    50: "#fef3e2",
                    100: "#fde4bd",
                    200: "#fbd493",
                    300: "#f9c369",
                    400: "#f7b040",
                    500: "#f59e0b", // Main brand color (amber)
                    600: "#d97706",
                    700: "#b45309",
                    800: "#92400e",
                    900: "#78350f",
                },
                secondary: {
                    50: "#f8fafc",
                    100: "#f1f5f9",
                    200: "#e2e8f0",
                    300: "#cbd5e1",
                    400: "#94a3b8",
                    500: "#64748b",
                    600: "#475569",
                    700: "#334155",
                    800: "#1e293b",
                    900: "#0f172a",
                },
                success: {
                    50: "#f0fdf4",
                    100: "#dcfce7",
                    500: "#22c55e",
                    600: "#16a34a",
                    700: "#15803d",
                },
                warning: {
                    50: "#fffbeb",
                    100: "#fef3c7",
                    500: "#f59e0b",
                    600: "#d97706",
                    700: "#b45309",
                },
                danger: {
                    50: "#fef2f2",
                    100: "#fee2e2",
                    500: "#ef4444",
                    600: "#dc2626",
                    700: "#b91c1c",
                },
            },
            fontFamily: {
                sans: ["Inter", "system-ui", "sans-serif"],
                mono: ["JetBrains Mono", "monospace"],
            },
            spacing: {
                18: "4.5rem",
                88: "22rem",
                128: "32rem",
            },
            borderRadius: {
                "4xl": "2rem",
            },
            boxShadow: {
                soft: "0 2px 15px -3px rgba(0, 0, 0, 0.07), 0 10px 20px -2px rgba(0, 0, 0, 0.04)",
                card: "0 1px 3px 0 rgba(0, 0, 0, 0.1), 0 1px 2px -1px rgba(0, 0, 0, 0.1)",
            },
            animation: {
                "pulse-slow": "pulse 3s cubic-bezier(0.4, 0, 0.6, 1) infinite",
                "slide-in": "slideIn 0.3s ease-out",
                "slide-up": "slideUp 0.3s ease-out",
                "fade-in": "fadeIn 0.2s ease-out",
            },
            keyframes: {
                slideIn: {
                    "0%": { transform: "translateY(-10px)", opacity: 0 },
                    "100%": { transform: "translateY(0)", opacity: 1 },
                },
                slideUp: {
                    "0%": { transform: "translateY(100%)", opacity: 0 },
                    "100%": { transform: "translateY(0)", opacity: 1 },
                },
                fadeIn: {
                    "0%": { opacity: 0 },
                    "100%": { opacity: 1 },
                },
            },
        },
    },
    plugins: [],
};
